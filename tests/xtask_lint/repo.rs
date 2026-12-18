use std::ffi::{OsStr, OsString};
use std::fs;
use std::path::{Path, PathBuf};

use crate::common;
use crate::config::{self, CaseConfig, OriginMain};

/// Copied from the real repository. Must follow `cargo xtask lint` dependencies.
const BASE_FILES: &[&str] = &[".editorconfig"];
const BASE_WORKFLOW: &str = include_str!("base-workflow.yml");
const BASE_WORKFLOW_PATH: &str = ".github/workflows/base.yml";
const WORKTREE_FOLDER: &str = "worktree";

/// Base commit, by default on `origin/main`, then HEAD commit adding the case input files.
pub(crate) struct TestRepo {
    /// Linked worktree root when the case config asks for one, else repository root.
    pub(crate) path: PathBuf,
}

impl TestRepo {
    pub(crate) fn create(
        tmp: &Path,
        path_var: &OsStr,
        case_folder: &Path,
        config: &CaseConfig,
    ) -> Result<Self, String> {
        let git = Git {
            tmp,
            path_var,
            repo: tmp.join("repo"),
        };
        fs::create_dir(&git.repo).map_err(common::path_error(&git.repo))?;
        git.run(&["init", "--quiet", "--initial-branch=main"])?;
        commit_base(&git, config)?;
        copy_inputs(case_folder, &git.repo)?;
        git.commit("head")?;
        let path = if config.worktree() {
            add_worktree(&git)?
        } else {
            git.repo
        };
        Ok(Self { path })
    }
}

fn add_worktree(git: &Git<'_>) -> Result<PathBuf, String> {
    let worktree = git.tmp.join(WORKTREE_FOLDER);
    let arg = worktree.to_str().ok_or("non-UTF-8 temporary path")?;
    git.run(&["worktree", "add", "--quiet", "--detach", arg])?;
    Ok(worktree)
}

fn commit_base(git: &Git<'_>, config: &CaseConfig) -> Result<(), String> {
    for file in BASE_FILES {
        copy_file(Path::new(file), &git.repo.join(file))?;
    }
    write_file(&git.repo.join(BASE_WORKFLOW_PATH), BASE_WORKFLOW)?;
    git.commit("base")?;
    match config.origin_main() {
        OriginMain::Base => git.run(&["update-ref", "refs/remotes/origin/main", "HEAD"])?,
        OriginMain::None => {}
        OriginMain::Unrelated => commit_unrelated_origin_main(git)?,
    }
    if config.ambiguous_origin_main() {
        git.run(&["branch", "origin/main", "refs/remotes/origin/main"])?;
    }
    Ok(())
}

fn commit_unrelated_origin_main(git: &Git<'_>) -> Result<(), String> {
    git.run(&["checkout", "--quiet", "--orphan", "unrelated"])?;
    git.commit("unrelated")?;
    git.run(&["update-ref", "refs/remotes/origin/main", "HEAD"])?;
    git.run(&["checkout", "--quiet", "main"])?;
    git.run(&["branch", "--quiet", "--delete", "--force", "unrelated"])
}

struct Git<'a> {
    tmp: &'a Path,
    path_var: &'a OsStr,
    repo: PathBuf,
}

impl Git<'_> {
    fn commit(&self, message: &str) -> Result<(), String> {
        self.run(&["add", "--all"])?;
        self.run(&[
            "-c",
            "user.name=GPEx Test",
            "-c",
            "user.email=test@gpex.invalid",
            "commit",
            "--quiet",
            "--allow-empty",
            "--message",
            message,
        ])
    }

    fn run(&self, args: &[&str]) -> Result<(), String> {
        let output = common::isolated_command("git", self.path_var, self.tmp)
            .args(args)
            .current_dir(&self.repo)
            .output()
            .map_err(|e| format!("git {}: {e}", args.join(" ")))?;
        if !output.status.success() {
            return Err(format!(
                "git {} failed: {}",
                args.join(" "),
                String::from_utf8_lossy(&output.stderr).trim()
            ));
        }
        Ok(())
    }
}

fn copy_inputs(case_folder: &Path, repo: &Path) -> Result<(), String> {
    for entry in fs::read_dir(case_folder).map_err(common::path_error(case_folder))? {
        let name = entry.map_err(common::path_error(case_folder))?.file_name();
        let lossy_name = name.to_string_lossy();
        if lossy_name == config::FILE_NAME || common::is_expected_file(&lossy_name) {
            continue;
        }
        copy_entry(&case_folder.join(name), repo)?;
    }
    Ok(())
}

fn copy_entry(source: &Path, target_folder: &Path) -> Result<(), String> {
    let name = source.file_name().expect("input path has a file name");
    if name == ".DS_Store" {
        return Ok(());
    }
    if common::is_hidden(name) {
        return Err(forbidden_input_error(source));
    }
    let target = target_folder.join(target_name(source, name)?);
    if !source.is_dir() {
        return copy_file(source, &target);
    }
    fs::create_dir_all(&target).map_err(common::path_error(&target))?;
    for entry in fs::read_dir(source).map_err(common::path_error(source))? {
        let name = entry.map_err(common::path_error(source))?.file_name();
        copy_entry(&source.join(name), &target)?;
    }
    Ok(())
}

fn target_name(source: &Path, name: &OsStr) -> Result<OsString, String> {
    match name.to_str().and_then(|name| name.strip_prefix("dot_")) {
        Some(suffix) if suffix.is_empty() || suffix == "git" || suffix.starts_with('.') => {
            Err(forbidden_input_error(source))
        }
        Some(suffix) => Ok(format!(".{suffix}").into()),
        None => Ok(name.to_owned()),
    }
}

fn forbidden_input_error(path: &Path) -> String {
    common::path_error(path)("forbidden input name")
}

fn copy_file(source: &Path, target: &Path) -> Result<(), String> {
    create_parent(target)?;
    fs::copy(source, target).map_err(common::path_error(source))?;
    Ok(())
}

fn write_file(target: &Path, content: &str) -> Result<(), String> {
    create_parent(target)?;
    fs::write(target, content).map_err(common::path_error(target))
}

fn create_parent(target: &Path) -> Result<(), String> {
    let parent = target.parent().expect("target path has a parent");
    fs::create_dir_all(parent).map_err(common::path_error(parent))
}
