use std::collections::BTreeSet;

use super::module_tree::ModuleTree;

#[derive(PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Coupling<'a> {
    pub(super) from: &'a str,
    pub(super) to: &'a str,
}

/// Couplings between the modules of `folder`.
pub(super) fn find<'a>(folder: &str, trees: &[ModuleTree<'a>]) -> BTreeSet<Coupling<'a>> {
    let mut couplings = BTreeSet::new();
    for tree in trees {
        for module in &tree.modules {
            if let Some(from) = folder_module(folder, module.file) {
                let targets = module
                    .uses
                    .iter()
                    .flat_map(|use_path| tree.resolve(module, use_path))
                    .filter_map(|target| folder_module(folder, target.file))
                    .filter(|to| *to != from);
                couplings.extend(targets.map(|to| Coupling { from, to }));
            }
        }
    }
    couplings
}

/// `None` for a file outside `folder`.
fn folder_module<'a>(folder: &str, file: &'a str) -> Option<&'a str> {
    let path = file.strip_prefix(folder)?.strip_prefix('/')?;
    Some(match path.split_once('/') {
        Some((subfolder, _)) => subfolder,
        None => path.strip_suffix(".rs").unwrap_or(path),
    })
}
