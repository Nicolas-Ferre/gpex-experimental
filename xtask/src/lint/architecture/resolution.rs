use super::module_tree::{Module, ModuleTree};
use super::scope::Use;

/// `use` item whose path leads to a module.
struct Import<'a> {
    /// `None` for a glob.
    name: Option<&'a str>,
    module_path: Vec<&'a str>,
}

/// Last modules reached by the `use` items of `module`, none for an external crate.
pub(super) fn targets<'a, 'b>(
    tree: &'b ModuleTree<'a>,
    module: &'b Module<'a>,
) -> impl Iterator<Item = &'b Module<'a>> {
    let imports = imports(tree, module);
    module
        .uses
        .iter()
        .filter_map(move |item| {
            (1..=item.path.len())
                .rev()
                .find_map(|length| module_path(tree, module, &imports, &item.path[..length]))
        })
        .flat_map(|path| {
            tree.modules
                .iter()
                .filter(move |module| module.path == path)
        })
}

/// Repeated because a path can start with a name imported by any other `use` item.
fn imports<'a>(tree: &ModuleTree<'a>, module: &Module<'a>) -> Vec<Import<'a>> {
    let mut imports = Vec::new();
    loop {
        let new_imports: Vec<_> = module
            .uses
            .iter()
            .filter_map(|item| import(tree, module, &imports, item))
            .collect();
        if new_imports.len() <= imports.len() {
            return imports;
        }
        imports = new_imports;
    }
}

fn import<'a>(
    tree: &ModuleTree<'a>,
    module: &Module<'a>,
    imports: &[Import<'a>],
    item: &'a Use,
) -> Option<Import<'a>> {
    Some(Import {
        name: item.name.as_deref(),
        module_path: module_path(tree, module, imports, &item.path)?,
    })
}

fn module_path<'a>(
    tree: &ModuleTree<'a>,
    module: &Module<'a>,
    imports: &[Import<'a>],
    path: &'a [String],
) -> Option<Vec<&'a str>> {
    let (first, others) = path.split_first()?;
    let first_path =
        next_path(tree, &module.path, first).or_else(|| imported_path(tree, imports, first))?;
    others
        .iter()
        .try_fold(first_path, |path, segment| next_path(tree, &path, segment))
}

fn next_path<'a>(
    tree: &ModuleTree<'a>,
    path: &[&'a str],
    segment: &'a str,
) -> Option<Vec<&'a str>> {
    match segment {
        "crate" => Some(Vec::new()),
        "self" => Some(path.to_vec()),
        "super" => path.split_last().map(|(_, parent)| parent.to_vec()),
        name => {
            let child_path = [path, &[name]].concat();
            tree.modules
                .iter()
                .any(|module| module.path == child_path)
                .then_some(child_path)
        }
    }
}

fn imported_path<'a>(
    tree: &ModuleTree<'a>,
    imports: &[Import<'a>],
    name: &'a str,
) -> Option<Vec<&'a str>> {
    imports.iter().find_map(|import| match import.name {
        Some(import_name) => (import_name == name).then(|| import.module_path.clone()),
        None => next_path(tree, &import.module_path, name),
    })
}
