use std::env;
use std::ffi::{OsStr, OsString};
use std::process::Command;

use super::step::{self, Outcome, Step};

pub(super) const STEP: Step = Step {
    name: "git-diff",
    tool: None,
    run,
};

fn run() -> Outcome {
    match diff_base() {
        Ok(diff_base) => {
            let args = [OsStr::new("diff"), &diff_base, OsStr::new("--check")];
            step::run("git", args)
        }
        Err(outcome) => outcome,
    }
}

fn diff_base() -> Result<OsString, Outcome> {
    if let Some(base_ref) = env::var_os("BASE_REF").filter(|base_ref| !base_ref.is_empty()) {
        return Ok(base_ref);
    }
    let output = Command::new("git")
        .args(["merge-base", "HEAD", "origin/main"])
        .output()
        .map_err(|e| step::outcome("git", &[], Err(e)))?;
    if output.status.success() {
        return Ok(String::from_utf8_lossy(&output.stdout).trim_end().into());
    }
    let mut outcome = step::outcome("git", &output.stderr, Ok(output.status));
    if outcome.logs.is_empty() {
        "error: no common ancestor between HEAD and origin/main".clone_into(&mut outcome.logs);
    }
    Err(outcome)
}
