#[path = "../common/mod.rs"]
mod common;
mod paths;
mod repo;

use std::collections::BTreeMap;
use std::env;
use std::io::{self, Error, Read};
use std::path::Path;
use std::process::{Command, ExitCode, Stdio};

use libtest_mimic::Failed;
use repo::TestRepo;

const CASES_FOLDER: &str = "lints";
const EXPECTED_FILE: &str = "expected.log";

fn main() -> ExitCode {
    common::run_snapshot_tests(CASES_FOLDER, run_case)
}

fn run_case(case_folder: &Path) -> Result<BTreeMap<String, String>, Failed> {
    let output = run_lint(case_folder)?;
    Ok(BTreeMap::from([(EXPECTED_FILE.into(), output)]))
}

fn run_lint(case_folder: &Path) -> Result<String, String> {
    let path_var = env::var_os("PATH").unwrap_or_default();
    let tmp = tempfile::tempdir().map_err(|e| format!("temp directory: {e}"))?;
    let repo = TestRepo::create(tmp.path(), &path_var, case_folder)?;
    let mut command = repo::isolated_command("bash", &path_var, tmp.path());
    command
        .arg("scripts/lint.sh")
        .current_dir(&repo.path)
        .stdin(Stdio::null())
        .env("NO_COLOR", "1")
        .env("ZIZMOR_OFFLINE", "true");
    let (output, exit_code) = run_with_shared_output(command)?;
    let output = String::from_utf8_lossy(&output).replace(&repo.base_sha, "<BASE_SHA>");
    Ok(format!("{output}\nexit code: {exit_code}\n"))
}

/// Keeps the write order of stdout and stderr.
fn run_with_shared_output(mut command: Command) -> Result<(Vec<u8>, i32), String> {
    let error = |e: Error| format!("bash scripts/lint.sh: {e}");
    let (mut reader, writer) = io::pipe().map_err(error)?;
    command
        .stdout(writer.try_clone().map_err(error)?)
        .stderr(writer);
    let mut child = command.spawn().map_err(error)?;
    // `command` holds pipe writers, which would keep reading from ending after the child exits.
    drop(command);
    let mut output = Vec::new();
    let read = reader.read_to_end(&mut output);
    // Waits even if reading failed, so that lint.sh does not outlive its temp directory.
    let status = child.wait().map_err(error)?;
    read.map_err(error)?;
    let exit_code = status
        .code()
        .ok_or_else(|| format!("lint.sh killed: {status}"))?;
    Ok((output, exit_code))
}
