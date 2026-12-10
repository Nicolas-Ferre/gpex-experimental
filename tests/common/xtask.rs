use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};

use libtest_mimic::Failed;
use serde_json::Value;

const PACKAGE: &str = "xtask";

pub(crate) fn run_snapshot_tests(
    folder: &str,
    run: impl Fn(&Path, &Path) -> Result<BTreeMap<String, String>, Failed> + Send + Sync + 'static,
) -> ExitCode {
    let xtask = match build_xtask() {
        Ok(xtask) => xtask,
        Err(error) => {
            eprintln!("{error}");
            return ExitCode::FAILURE;
        }
    };
    super::run_snapshot_tests(folder, move |case_folder| run(&xtask, case_folder))
}

fn build_xtask() -> Result<PathBuf, String> {
    let output = Command::new(env!("CARGO"))
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args([
            "build",
            "--locked",
            "--quiet",
            "--package",
            PACKAGE,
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
        .filter(|message| message["target"]["name"] == PACKAGE)
        .find_map(|message| message["executable"].as_str().map(PathBuf::from))
        .ok_or_else(|| "xtask build: no executable produced".into())
}
