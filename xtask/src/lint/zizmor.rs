use std::ffi::OsStr;

use super::step::{self, Outcome, Step};

const TOOL: &str = "zizmor";

pub(super) const STEP: Step = Step {
    name: TOOL,
    tool: Some(TOOL),
    run,
};

fn run() -> Outcome {
    let args = ["--quiet", "--persona=auditor", "--strict-collection", "."];
    step::run(TOOL, args.map(OsStr::new))
}
