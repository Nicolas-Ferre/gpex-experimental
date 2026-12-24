use std::collections::{BTreeSet, HashSet};

use super::diagram;
use super::layout::Section;

pub(super) fn errors(section: &Section<'_>, modules: &BTreeSet<String>) -> Vec<String> {
    let folder = section.folder;
    let mut nodes = HashSet::new();
    let unknown_node_errors: Vec<_> = diagram::nodes(section)
        .filter(|(_, node)| nodes.insert(*node) && !modules.contains(*node))
        .map(|(line, node)| {
            section.error(
                line,
                &format!("node `{node}` is not a module of `{folder}`"),
            )
        })
        .collect();
    modules
        .iter()
        .filter(|module| !nodes.contains(module.as_str()))
        .map(|module| {
            let message = format!("missing module `{module}` in `{folder}` diagram");
            section.heading_error(&message)
        })
        .chain(unknown_node_errors)
        .collect()
}
