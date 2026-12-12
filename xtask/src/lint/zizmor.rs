use std::ffi::OsStr;
use std::process::ExitCode;

use super::step::{self, Outcome};

pub(super) const TOOL: &str = "zizmor";

pub(super) fn run() -> Result<Outcome, ExitCode> {
    let args = ["--quiet", "--persona=auditor", "--strict-collection", "."];
    Ok(step::run(step::command(TOOL, args.map(OsStr::new))))
}
