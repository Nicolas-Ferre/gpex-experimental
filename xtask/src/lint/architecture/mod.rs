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
    files
        .iter()
        .flat_map(file_items)
        .filter_map(|item| match item {
            Ok(section) => {
                let is_duplicate = !folders.insert(section.folder);
                heading::error(&section, is_duplicate)
            }
            Err(e) => Some(e),
        })
        .collect()
}

fn file_items(file: &Result<File, String>) -> Vec<Result<Section<'_>, String>> {
    file.as_ref()
        .map_err(Clone::clone)
        .and_then(|file| layout::sections(&file.path, &file.content))
        .map_or_else(
            |e| vec![Err(e)],
            |sections| sections.into_iter().map(Ok).collect(),
        )
}
