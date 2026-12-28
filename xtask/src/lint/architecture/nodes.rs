use std::collections::{BTreeSet, HashSet};

use super::diagram;
use super::layout::{LineError, Section};

pub(super) fn errors(section: &Section<'_>, modules: &BTreeSet<String>) -> Vec<LineError> {
    let folder = section.folder;
    let mut nodes = HashSet::new();
    let first_occurrences: Vec<_> = diagram::node_occurrences(section)
        .filter(|node| nodes.insert(node.module))
        .collect();
    let unknown_node_errors = first_occurrences
        .into_iter()
        .filter(|node| !modules.contains(node.module))
        .map(|node| LineError {
            line: node.line,
            message: format!("node `{}` is not a module of `{folder}`", node.module),
        });
    modules
        .iter()
        .filter(|module| !nodes.contains(module.as_str()))
        .map(|module| {
            section.heading_error(format!("missing module `{module}` in `{folder}` diagram"))
        })
        .chain(unknown_node_errors)
        .collect()
}
