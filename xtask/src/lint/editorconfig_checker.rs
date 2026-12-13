use super::step::{self, Outcome, Step};

const TOOL: &str = "editorconfig-checker";

pub(super) const STEP: Step = Step {
    name: TOOL,
    tool: Some(TOOL),
    run,
};

fn run() -> Outcome {
    step::run(TOOL, [])
}
