use std::collections::BTreeMap;
use std::env;
use std::ffi::OsStr;
use std::fmt::Display;
use std::fs;
use std::io::{self, Error, ErrorKind, Read};
use std::iter;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};
use std::sync::Arc;

use libtest_mimic::{Arguments, Failed, Trial};
use serde_json::Value;
use similar::TextDiff;

const CASES_PARENT_FOLDER: &str = "test_cases";
const EXPECTED_FILE_PREFIX: &str = "expected";
const XTASK_PACKAGE: &str = "xtask";

/// Runs one test per case folder of `test_cases/<folder>/`.
///
/// `run` is called from the repository root, with the case folder path relative to it.
/// It returns the actual content of each expected file, keyed by its top-level `expected*` name.
/// A missing expected file is created with its actual content, and fails the test.
/// An existing expected file that is not returned fails the test.
pub(crate) fn run_snapshot_tests(
    folder: &str,
    run: impl Fn(&Path) -> Result<BTreeMap<String, String>, Failed> + Send + Sync + 'static,
) -> ExitCode {
    let args = Arguments::from_args();
    let root = env!("CARGO_MANIFEST_DIR");
    if let Err(error) = env::set_current_dir(root) {
        eprintln!("{root}: {error}");
        return ExitCode::FAILURE;
    }
    let cases_folder = Path::new(CASES_PARENT_FOLDER).join(folder);
    let names = match case_folder_names(&cases_folder) {
        Ok(names) => names,
        Err(error) => {
            eprintln!("{}: {error}", cases_folder.display());
            return ExitCode::FAILURE;
        }
    };
    let run = Arc::new(run);
    let trials = names
        .into_iter()
        .map(|name| {
            let case_folder = cases_folder.join(&name);
            let run = Arc::clone(&run);
            Trial::test(format!("{folder}/{name}"), move || {
                check_case(&case_folder, run(&case_folder))
            })
        })
        .collect();
    libtest_mimic::run(&args, trials).exit_code()
}

#[allow(dead_code, reason = "unused by the `lints` suite")]
pub(super) fn build_xtask() -> Result<PathBuf, String> {
    let output = Command::new(env!("CARGO"))
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args([
            "build",
            "--locked",
            "--quiet",
            "--package",
            XTASK_PACKAGE,
            "--message-format=json-render-diagnostics",
        ])
        .stderr(Stdio::inherit())
        .output()
        .map_err(|e| format!("xtask build: {e}"))?;
    if !output.status.success() {
        return Err(format!("xtask build: {}", output.status));
    }
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .filter(|message| message["target"]["name"] == XTASK_PACKAGE)
        .find_map(|message| message["executable"].as_str().map(PathBuf::from))
        .ok_or_else(|| "xtask build: no executable produced".into())
}

pub(super) fn isolated_command(
    program: impl AsRef<OsStr>,
    path_var: &OsStr,
    home: &Path,
) -> Command {
    let mut command = Command::new(program);
    command
        .env_clear()
        .stdin(Stdio::null())
        .env("PATH", path_var)
        .env("HOME", home)
        .env("LC_ALL", "C")
        .env("GIT_CONFIG_NOSYSTEM", "1");
    command
}

/// Returns stdout and stderr in write order, then the exit code line.
pub(super) fn run_with_shared_output(mut command: Command) -> Result<String, String> {
    let program = iter::once(command.get_program())
        .chain(command.get_args())
        .map(OsStr::to_string_lossy)
        .collect::<Vec<_>>()
        .join(" ");
    let error = |e: Error| format!("{program}: {e}");
    let (mut reader, writer) = io::pipe().map_err(error)?;
    command
        .stdout(writer.try_clone().map_err(error)?)
        .stderr(writer);
    let mut child = command.spawn().map_err(error)?;
    // `command` holds pipe writers, which would keep reading from ending after the child exits.
    drop(command);
    let mut output = Vec::new();
    let read = reader.read_to_end(&mut output);
    // Waits even if reading failed, so that the child does not outlive the caller's temp directory.
    let status = child.wait().map_err(error)?;
    read.map_err(error)?;
    let exit_code = status
        .code()
        .ok_or_else(|| format!("{program} killed: {status}"))?;
    let output = String::from_utf8_lossy(&output);
    Ok(format!("{output}\nexit code: {exit_code}\n"))
}

/// Whether `name`, relative to a case folder, is a top-level expected file.
pub(crate) fn is_expected_file(name: &str) -> bool {
    name.starts_with(EXPECTED_FILE_PREFIX) && !name.contains('/')
}

pub(crate) fn is_hidden(name: &OsStr) -> bool {
    name.as_encoded_bytes().starts_with(b".")
}

/// Returns a function prefixing an error with `path`.
pub(crate) fn path_error<E: Display>(path: &Path) -> impl Fn(E) -> String + '_ {
    move |e| format!("{}: {e}", path.display())
}

fn case_folder_names(cases_folder: &Path) -> Result<Vec<String>, Error> {
    let mut names = Vec::new();
    for entry in fs::read_dir(cases_folder)? {
        let entry = entry?;
        let name = entry.file_name();
        if entry.file_type()?.is_dir() && !is_hidden(&name) {
            let name = name.into_string().map_err(|name| {
                Error::other(format!("invalid case folder name {}", name.display()))
            })?;
            names.push(name);
        }
    }
    names.sort();
    if names.is_empty() {
        return Err(Error::other("no test case found"));
    }
    Ok(names)
}

fn check_case(
    case_folder: &Path,
    actual_contents: Result<BTreeMap<String, String>, Failed>,
) -> Result<(), Failed> {
    let folder = case_folder.display();
    let actual_contents = actual_contents
        .map_err(|e| format!("{folder}: {}", e.message().unwrap_or("run failed")))?;
    if let Some(name) = actual_contents.keys().find(|name| !is_expected_file(name)) {
        return Err(format!("{folder}: invalid expected file name `{name}`").into());
    }
    let mut errors: Vec<_> = actual_contents
        .iter()
        .filter_map(|(name, actual)| check_expected_file(&case_folder.join(name), actual).err())
        .collect();
    errors.extend(not_produced_errors(case_folder, &actual_contents).unwrap_or_else(|e| vec![e]));
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors.join("\n\n").into())
    }
}

fn not_produced_errors(
    case_folder: &Path,
    actual_contents: &BTreeMap<String, String>,
) -> Result<Vec<String>, String> {
    let mut errors = Vec::new();
    for entry in fs::read_dir(case_folder).map_err(path_error(case_folder))? {
        let name = entry.map_err(path_error(case_folder))?.file_name();
        let name = name.to_string_lossy();
        if is_expected_file(&name) && !actual_contents.contains_key(&*name) {
            errors.push(path_error(&case_folder.join(&*name))("not produced"));
        }
    }
    errors.sort();
    Ok(errors)
}

fn check_expected_file(path: &Path, actual: &str) -> Result<(), String> {
    let path_display = path.display();
    match fs::read_to_string(path) {
        Ok(expected) if expected == actual => Ok(()),
        Ok(expected) => {
            let diff = TextDiff::from_lines(&expected, actual)
                .unified_diff()
                .header("expected", "actual")
                .to_string();
            Err(format!("{path_display}:\n{}", diff.trim_end_matches('\n')))
        }
        Err(error) if error.kind() == ErrorKind::NotFound => {
            fs::write(path, actual).map_err(|e| format!("{path_display}: {e}"))?;
            Err(format!("{path_display}: created, review it"))
        }
        Err(error) => Err(format!("{path_display}: {error}")),
    }
}
