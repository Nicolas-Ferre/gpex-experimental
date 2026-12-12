use super::step::{self, Step};

pub(super) fn step() -> Step {
    Step {
        name: "editorconfig-checker",
        command: step::command("editorconfig-checker", []),
    }
}
