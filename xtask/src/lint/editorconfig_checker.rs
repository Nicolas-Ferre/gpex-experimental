use std::process::ExitCode;

use super::step::{self, Outcome};

pub(super) const TOOL: &str = "editorconfig-checker";

pub(super) fn run() -> Result<Outcome, ExitCode> {
    Ok(step::run(step::command(TOOL, [])))
}
