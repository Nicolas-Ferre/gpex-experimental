use std::env;
use std::ffi::OsString;
use std::process::{Command, ExitCode, Stdio};

use super::step::{self, Step};

pub(super) fn step() -> Result<Step, ExitCode> {
    let diff_base = diff_base()?;
    let args = ["diff".as_ref(), diff_base.as_os_str(), "--check".as_ref()];
    Ok(Step {
        name: "git-diff",
        command: step::command("git", args),
    })
}

fn diff_base() -> Result<OsString, ExitCode> {
    if let Some(base_ref) = env::var_os("BASE_REF").filter(|base_ref| !base_ref.is_empty()) {
        return Ok(base_ref);
    }
    let output = Command::new("git")
        .args(["merge-base", "HEAD", "origin/main"])
        .stderr(Stdio::inherit())
        .output()
        .map_err(|e| {
            eprintln!("error: git: {e}");
            ExitCode::FAILURE
        })?;
    if !output.status.success() {
        let exit_code = output
            .status
            .code()
            .and_then(|code| u8::try_from(code).ok());
        return Err(exit_code.map_or(ExitCode::FAILURE, ExitCode::from));
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim_end().into())
}
