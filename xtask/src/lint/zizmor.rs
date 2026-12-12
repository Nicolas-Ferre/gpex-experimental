use std::ffi::OsStr;

use super::step::{self, Step};

pub(super) fn step() -> Step {
    let args = ["--quiet", "--persona=auditor", "--strict-collection", "."];
    Step {
        name: "zizmor",
        command: step::command("zizmor", args.map(OsStr::new)),
    }
}
