mod diagram;
mod files;
mod heading;
mod layout;
mod modules;
mod nodes;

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
                    errors.extend(section_errors(section, is_duplicate));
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

/// `is_duplicate`: the folder has a heading earlier, in any checked file.
fn section_errors(section: &Section<'_>, is_duplicate: bool) -> Vec<String> {
    let mut errors = Vec::new();
    if let Some(error) = heading::path_error(section) {
        errors.push(error);
    } else {
        if is_duplicate {
            errors.push(heading::duplicate_error(section));
        }
        match modules::load(section.folder) {
            Ok(modules) => errors.extend(nodes::errors(section, &modules)),
            Err(e) => errors.push(section.heading_error(e)),
        }
    }
    errors.extend(diagram::errors(section));
    errors.sort_by_key(|(line, _)| *line);
    errors
        .into_iter()
        .map(|(line, message)| section.error(line, &message))
        .collect()
}
