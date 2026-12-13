use std::env;
use std::ffi::{OsStr, OsString};
use std::fmt::Write;
use std::process::Command;

use super::step::{self, Outcome, Step};

const TOOL: &str = "git";
const DEFAULT_BASE: &str = "origin/main";

pub(super) const STEP: Step = Step {
    name: "git-diff",
    tool: None,
    run,
};

fn run() -> Outcome {
    match diff_base() {
        Ok((diff_base, logs)) => step::run_after(
            TOOL,
            [OsStr::new("diff"), &diff_base, OsStr::new("--check")],
            logs,
        ),
        Err(outcome) => outcome,
    }
}

/// Also returns the `git merge-base` logs.
fn diff_base() -> Result<(OsString, Vec<u8>), Outcome> {
    if let Some(base_ref) = env::var_os("BASE_REF").filter(|base_ref| !base_ref.is_empty()) {
        return Ok((base_ref, Vec::new()));
    }
    let output = Command::new(TOOL)
        .args(["merge-base", "HEAD", DEFAULT_BASE])
        .output()
        .map_err(|e| step::outcome(TOOL, &[], Err(e)))?;
    if output.status.success() {
        let diff_base = String::from_utf8_lossy(&output.stdout).trim_end().into();
        return Ok((diff_base, output.stderr));
    }
    let mut outcome = step::outcome(TOOL, &output.stderr, Ok(output.status));
    if output.status.code() == Some(1) {
        if !outcome.logs.is_empty() {
            outcome.logs.push('\n');
        }
        let _ = write!(
            outcome.logs,
            "error: no common ancestor between HEAD and {DEFAULT_BASE} \
            (shallow clone? fetch more history or set BASE_REF)"
        );
    }
    Err(outcome)
}
