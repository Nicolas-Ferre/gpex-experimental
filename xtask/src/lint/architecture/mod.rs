mod child_folders;
mod couplings;
mod diagram;
mod edges;
mod files;
mod heading;
mod layout;
mod module_tree;
mod modules;
mod nodes;
mod scope;
mod sources;

use std::collections::HashSet;

use super::step::{Outcome, Step};
use files::File;
use layout::Section;
use module_tree::ModuleTree;
use sources::Sources;

pub(super) const STEP: Step = Step {
    name: "architecture",
    tool: None,
    run,
};

fn run() -> Outcome {
    let files = files::load();
    let sections: Vec<_> = files.iter().map(sections).collect();
    let folders = valid_folders(&sections);
    let errors = check(&sections, &folders, &sources::load(&folders));
    Outcome {
        logs: errors.join("\n"),
        exit_code: u8::from(!errors.is_empty()),
    }
}

fn sections(file: &Result<File, String>) -> Result<Vec<Section<'_>>, String> {
    let file = file.as_ref().map_err(Clone::clone)?;
    layout::sections(&file.path, &file.content)
}

fn valid_folders<'a>(sections: &[Result<Vec<Section<'a>>, String>]) -> Vec<&'a str> {
    sections
        .iter()
        .flatten()
        .flatten()
        .filter(|section| heading::path_error(section).is_none())
        .map(|section| section.folder)
        .collect()
}

fn check(
    sections: &[Result<Vec<Section<'_>>, String>],
    valid_folders: &[&str],
    sources: &Sources,
) -> Vec<String> {
    let trees = module_tree::all(sources);
    let mut folders = HashSet::new();
    let mut errors = Vec::new();
    for file_sections in sections {
        match file_sections {
            Ok(sections) => {
                for section in sections {
                    let is_duplicate = !folders.insert(section.folder);
                    errors.extend(section_errors(section, is_duplicate, &trees));
                }
            }
            Err(e) => errors.push(e.clone()),
        }
    }
    errors.extend(sources::errors(sources, valid_folders));
    errors
}

/// `is_duplicate`: the folder has a heading earlier, in any checked file.
fn section_errors(
    section: &Section<'_>,
    is_duplicate: bool,
    trees: &[ModuleTree<'_>],
) -> Vec<String> {
    let mut errors = Vec::new();
    if let Some(error) = heading::path_error(section) {
        errors.push(error);
    } else {
        if is_duplicate {
            errors.push(heading::duplicate_error(section));
        }
        match modules::load(section.folder) {
            Ok(modules) => {
                errors.extend(nodes::errors(section, &modules));
                errors.extend(edges::errors(section, trees));
            }
            Err(e) => errors.push(section.heading_error(e)),
        }
    }
    errors.extend(diagram::errors(section));
    errors.sort_by_key(|error| error.line);
    errors.iter().map(|error| section.error(error)).collect()
}
