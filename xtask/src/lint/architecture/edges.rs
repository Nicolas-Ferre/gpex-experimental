use super::couplings;
use super::diagram;
use super::layout::{LineError, Section};
use super::module_tree::ModuleTree;

pub(super) fn errors(section: &Section<'_>, trees: &[ModuleTree<'_>]) -> Vec<LineError> {
    let folder = section.folder;
    couplings::find(folder, trees)
        .iter()
        .filter(|coupling| !diagram::has_edge(section, coupling.from, coupling.to))
        .map(|coupling| {
            section.heading_error(format!(
                "missing edge `{} --> {}` in `{folder}` diagram",
                coupling.from, coupling.to
            ))
        })
        .collect()
}
