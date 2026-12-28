use std::collections::{BTreeSet, HashSet};

use super::diagram;
use super::layout::Section;

pub(super) fn errors(section: &Section<'_>, modules: &BTreeSet<String>) -> Vec<(usize, String)> {
    let folder = section.folder;
    let mut nodes = HashSet::new();
    let first_occurrences: Vec<_> = diagram::nodes(section)
        .filter(|(_, node)| nodes.insert(*node))
        .collect();
    let unknown_node_errors = first_occurrences
        .into_iter()
        .filter(|(_, node)| !modules.contains(*node))
        .map(|(line, node)| (line, format!("node `{node}` is not a module of `{folder}`")));
    modules
        .iter()
        .filter(|module| !nodes.contains(module.as_str()))
        .map(|module| {
            section.heading_error(format!("missing module `{module}` in `{folder}` diagram"))
        })
        .chain(unknown_node_errors)
        .collect()
}
