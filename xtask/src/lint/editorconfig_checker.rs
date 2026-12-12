use std::process::ExitCode;

use super::step::{self, Outcome, Step};

const TOOL: &str = "editorconfig-checker";

pub(super) const STEP: Step = Step {
    name: TOOL,
    tool: Some(TOOL),
    run,
};

fn run() -> Result<Outcome, ExitCode> {
    Ok(step::run(TOOL, []))
}
