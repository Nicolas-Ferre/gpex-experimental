#[path = "../common/mod.rs"]
mod common;
mod config;
mod path_var;
mod repo;

use std::collections::BTreeMap;
use std::path::Path;
use std::process::{ExitCode, Stdio};

use config::CaseConfig;
use libtest_mimic::Failed;
use repo::TestRepo;

const CASES_FOLDER: &str = "lints";
const EXPECTED_FILE: &str = "expected.log";

fn main() -> ExitCode {
    common::run_snapshot_tests(CASES_FOLDER, run_case)
}

fn run_case(case_folder: &Path) -> Result<BTreeMap<String, String>, Failed> {
    let host_folders = path_var::absolute_host_folders();
    let config = CaseConfig::load(case_folder, &host_folders)?;
    let tmp = tempfile::tempdir().map_err(|e| format!("temp directory: {e}"))?;
    let repo = TestRepo::create(tmp.path(), &path_var::join(&host_folders)?, case_folder)?;
    let lint_path_var =
        path_var::without_commands(&host_folders, config.unavailable_commands(), tmp.path())?;
    let mut command = common::isolated_command("bash", &lint_path_var, tmp.path());
    command
        .arg("scripts/lint.sh")
        .current_dir(&repo.path)
        .stdin(Stdio::null())
        .env("NO_COLOR", "1")
        .env("ZIZMOR_OFFLINE", "true");
    config.add_env(&mut command)?;
    let output = common::run_with_shared_output(command)?.replace(&repo.base_sha, "<BASE_SHA>");
    Ok(BTreeMap::from([(EXPECTED_FILE.into(), output)]))
}
