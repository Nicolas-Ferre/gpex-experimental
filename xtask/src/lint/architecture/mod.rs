mod diagram;
mod files;
mod heading;
mod layout;

use std::collections::HashSet;

use super::step::{Outcome, Step};
use files::File;
use layout::Section;

pub(super) const STEP: Step = Step {
    name: "architecture",
    tool: None,
    run,
};

fn run() -> Outcome {
    let errors = check(&files::load());
    Outcome {
        logs: errors.join("\n"),
        exit_code: u8::from(!errors.is_empty()),
    }
}

fn check(files: &[Result<File, String>]) -> Vec<String> {
    let mut folders = HashSet::new();
    let mut errors = Vec::new();
    for file in files {
        match sections(file) {
            Ok(sections) => {
                for section in &sections {
                    let is_duplicate = !folders.insert(section.folder);
                    errors.extend(heading::error(section, is_duplicate));
                    errors.extend(diagram::errors(section));
                }
            }
            Err(e) => errors.push(e),
        }
    }
    errors
}

fn sections(file: &Result<File, String>) -> Result<Vec<Section<'_>>, String> {
    let file = file.as_ref().map_err(Clone::clone)?;
    layout::sections(&file.path, &file.content)
}
