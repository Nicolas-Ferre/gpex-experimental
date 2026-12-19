use std::collections::BTreeMap;
use std::fs;
use std::io::ErrorKind;
use std::path::{self, Component, Path, PathBuf};
use std::process::Command;

use serde::Deserialize;

use crate::{common, path_var};

pub(crate) const FILE_NAME: &str = "case.json";

pub(crate) struct CaseConfig {
    path: PathBuf,
    file: ConfigFile,
}

#[derive(Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct ConfigFile {
    ambiguous_origin_main: bool,
    current_dir: PathBuf,
    env: BTreeMap<String, String>,
    non_executable_commands: Vec<String>,
    origin_main: OriginMain,
    unavailable_commands: Vec<String>,
    worktree: bool,
}

#[derive(Default, Deserialize, Clone, Copy)]
#[serde(rename_all = "lowercase")]
pub(super) enum OriginMain {
    #[default]
    Base,
    None,
    Unrelated,
}

impl CaseConfig {
    pub(crate) fn load(case_folder: &Path, host_folders: &[PathBuf]) -> Result<Self, String> {
        let path = case_folder.join(FILE_NAME);
        let file = match fs::read_to_string(&path) {
            Ok(content) => serde_json::from_str(&content).map_err(common::path_error(&path))?,
            Err(e) if e.kind() == ErrorKind::NotFound => ConfigFile::default(),
            Err(e) => return Err(common::path_error(&path)(e)),
        };
        file.check(host_folders)
            .map_err(common::path_error(&path))?;
        Ok(Self { path, file })
    }

    pub(super) fn ambiguous_origin_main(&self) -> bool {
        self.file.ambiguous_origin_main
    }

    pub(super) fn run_folder(&self, repo: &Path) -> Result<PathBuf, String> {
        let folder = repo.join(&self.file.current_dir);
        if !folder.is_dir() {
            return Err(common::path_error(&self.path)(format!(
                "current folder `{}` not found or not a folder",
                self.file.current_dir.display()
            )));
        }
        Ok(folder)
    }

    pub(super) fn non_executable_commands(&self) -> &[String] {
        &self.file.non_executable_commands
    }

    pub(super) fn origin_main(&self) -> OriginMain {
        self.file.origin_main
    }

    pub(crate) fn unavailable_commands(&self) -> &[String] {
        &self.file.unavailable_commands
    }

    pub(super) fn worktree(&self) -> bool {
        self.file.worktree
    }

    /// Variables already set on `command` by the harness are reserved, so call it after setting them.
    pub(crate) fn add_env(&self, command: &mut Command) -> Result<(), String> {
        if let Some(name) = self
            .file
            .env
            .keys()
            .find(|name| command.get_envs().any(|(set, _)| set == name.as_str()))
        {
            return Err(common::path_error(&self.path)(format!(
                "reserved environment variable `{name}`"
            )));
        }
        command.envs(&self.file.env);
        Ok(())
    }
}

impl ConfigFile {
    fn check(&self, host_folders: &[PathBuf]) -> Result<(), String> {
        check_current_dir(&self.current_dir)?;
        if let Some(name) = self
            .env
            .keys()
            .find(|name| name.is_empty() || name.contains(['=', '\0']))
        {
            return Err(format!("invalid environment variable name `{name}`"));
        }
        for name in &self.non_executable_commands {
            check_command_name(name)?;
        }
        for name in &self.unavailable_commands {
            check_command_name(name)?;
            if !host_folders
                .iter()
                .any(|folder| path_var::contains_command(folder, name))
            {
                return Err(format!("command `{name}` to make unavailable not found"));
            }
        }
        Ok(())
    }
}

fn check_current_dir(path: &Path) -> Result<(), String> {
    if !path
        .components()
        .all(|component| matches!(component, Component::Normal(_) | Component::CurDir))
    {
        return Err(format!("invalid current folder `{}`", path.display()));
    }
    Ok(())
}

fn check_command_name(name: &str) -> Result<(), String> {
    if matches!(name, "" | "." | "..") || name.contains(path::is_separator) {
        return Err(format!("invalid command name `{name}`"));
    }
    Ok(())
}
