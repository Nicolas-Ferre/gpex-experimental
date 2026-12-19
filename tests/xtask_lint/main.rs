#[path = "../common/mod.rs"]
mod common;
mod config;
mod path_var;
mod repo;

use std::collections::BTreeMap;
use std::path::Path;
use std::process::ExitCode;

use config::CaseConfig;
use libtest_mimic::Failed;
use repo::TestRepo;

const CASES_FOLDER: &str = "xtask_lint";
const EXPECTED_FILE: &str = "expected.log";

fn main() -> ExitCode {
    common::xtask::run_snapshot_tests(CASES_FOLDER, run_case)
}

fn run_case(xtask: &Path, case_folder: &Path) -> Result<BTreeMap<String, String>, Failed> {
    let host_folders = path_var::absolute_host_folders();
    let config = CaseConfig::load(case_folder, &host_folders)?;
    let tmp = tempfile::tempdir().map_err(|e| format!("temp directory: {e}"))?;
    let repo = TestRepo::create(
        tmp.path(),
        &path_var::join(&host_folders)?,
        case_folder,
        &config,
    )?;
    let lint_path_var = path_var::with_non_executable_files(
        path_var::without_commands(&host_folders, config.unavailable_commands(), tmp.path())?,
        config.non_executable_commands(),
        tmp.path(),
    )?;
    let mut command = common::isolated_command(xtask, &lint_path_var, tmp.path());
    command
        .arg("lint")
        .current_dir(config.run_folder(&repo.path)?)
        .env("NO_COLOR", "1")
        .env("ZIZMOR_OFFLINE", "true");
    config.add_env(&mut command)?;
    let output = common::run_with_shared_output(command)?;
    // Linters print native paths.
    let output = if cfg!(windows) {
        output.replace('\\', "/")
    } else {
        output
    };
    Ok(BTreeMap::from([(EXPECTED_FILE.into(), output)]))
}
