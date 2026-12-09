#[path = "../common/mod.rs"]
mod common;

use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::fs;
use std::path::Path;
use std::process::ExitCode;

use libtest_mimic::Failed;
use serde::Deserialize;

const CASES_FOLDER: &str = "xtask";
const CONFIG_FILE: &str = "case.json";
const EXPECTED_FILE: &str = "expected.log";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CaseConfig {
    args: Vec<String>,
}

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
    let config = CaseConfig::load(case_folder)?;
    let tmp = tempfile::tempdir().map_err(|e| format!("temp directory: {e}"))?;
    let mut command = common::isolated_command(xtask, OsStr::new(""), tmp.path());
    command.args(&config.args).current_dir(tmp.path());
    let output = common::run_with_shared_output(command)?;
    Ok(BTreeMap::from([(EXPECTED_FILE.into(), output)]))
}

impl CaseConfig {
    fn load(case_folder: &Path) -> Result<Self, String> {
        let path = case_folder.join(CONFIG_FILE);
        let content = fs::read_to_string(&path).map_err(common::path_error(&path))?;
        serde_json::from_str(&content).map_err(common::path_error(&path))
    }
}
