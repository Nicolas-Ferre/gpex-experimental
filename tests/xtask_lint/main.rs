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
    let xtask = match common::build_xtask() {
        Ok(xtask) => xtask,
        Err(error) => {
            eprintln!("{error}");
            return ExitCode::FAILURE;
        }
    };
    common::run_snapshot_tests(CASES_FOLDER, move |case_folder| {
        run_case(&xtask, case_folder)
    })
}

fn run_case(xtask: &Path, case_folder: &Path) -> Result<BTreeMap<String, String>, Failed> {
    let host_folders = path_var::absolute_host_folders();
    let config = CaseConfig::load(case_folder, &host_folders)?;
    let tmp = tempfile::tempdir().map_err(|e| format!("temp directory: {e}"))?;
    let repo = TestRepo::create(
        tmp.path(),
        &path_var::join(&host_folders)?,
        case_folder,
        config.no_origin_main(),
    )?;
    let lint_path_var =
        path_var::without_commands(&host_folders, config.unavailable_commands(), tmp.path())?;
    let mut command = common::isolated_command(xtask, &lint_path_var, tmp.path());
    command
        .arg("lint")
        .current_dir(&repo.path)
        .env("NO_COLOR", "1")
        .env("ZIZMOR_OFFLINE", "true");
    config.add_env(&mut command)?;
    let output = common::run_with_shared_output(command)?.replace(&repo.base_sha, "<BASE_SHA>");
    Ok(BTreeMap::from([(EXPECTED_FILE.into(), output)]))
}
