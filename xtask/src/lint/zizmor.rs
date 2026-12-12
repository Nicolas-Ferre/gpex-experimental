use std::ffi::OsStr;
use std::process::ExitCode;

use super::step::{self, Outcome, Step};

const TOOL: &str = "zizmor";

pub(super) const STEP: Step = Step {
    name: TOOL,
    tool: Some(TOOL),
    run,
};

fn run() -> Result<Outcome, ExitCode> {
    let args = ["--quiet", "--persona=auditor", "--strict-collection", "."];
    Ok(step::run(TOOL, args.map(OsStr::new)))
}
