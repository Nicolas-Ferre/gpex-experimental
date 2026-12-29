use std::collections::HashSet;

use super::child_folders::ChildFolders;
use super::scope::{Child, Scope, Use};
use super::sources::Sources;

pub(super) struct Module<'a> {
    /// Names from the crate root, whose path is empty.
    pub(super) path: Vec<&'a str>,
    pub(super) file: &'a str,
    pub(super) uses: &'a [Use],
}

pub(super) struct ModuleTree<'a> {
    sources: &'a Sources,
    /// Several modules can have the same path (e.g. one `#[path]` per platform).
    pub(super) modules: Vec<Module<'a>>,
}

/// Crate roots are the files not declared by another file.
pub(super) fn all(sources: &Sources) -> Vec<ModuleTree<'_>> {
    let trees: Vec<_> = sources
        .keys()
        .map(|file| ModuleTree::from_root(file, sources))
        .collect();
    let declared_files: HashSet<_> = trees.iter().flat_map(ModuleTree::declared_files).collect();
    trees
        .into_iter()
        .filter(|tree| !declared_files.contains(tree.root_file()))
        .collect()
}

impl<'a> ModuleTree<'a> {
    fn from_root(file: &'a str, sources: &'a Sources) -> Self {
        let mut tree = Self {
            sources,
            modules: Vec::new(),
        };
        tree.add_file(Vec::new(), file, true);
        tree
    }

    fn root_file(&self) -> &'a str {
        self.modules[0].file
    }

    fn declared_files(&self) -> impl Iterator<Item = &'a str> {
        let root_file = self.root_file();
        self.modules
            .iter()
            .map(|module| module.file)
            .filter(move |file| *file != root_file)
    }

    fn add_file(&mut self, path: Vec<&'a str>, file: &'a str, owns_folder: bool) {
        // A file that cannot be parsed is still a module referenced by other ones.
        let scope = self.sources[file].as_ref().ok();
        self.add_module(path, file, scope, &ChildFolders::of_file(file, owns_folder));
    }

    fn add_module(
        &mut self,
        path: Vec<&'a str>,
        file: &'a str,
        scope: Option<&'a Scope>,
        folders: &ChildFolders,
    ) {
        self.modules.push(Module {
            path: path.clone(),
            file,
            uses: scope.map_or(&[], |scope| &scope.uses),
        });
        for child in scope.into_iter().flat_map(|scope| &scope.children) {
            let child_path = [path.as_slice(), &[&child.name]].concat();
            if let Some(scope) = &child.inline_scope {
                let folders = folders.of_inline_module(child);
                self.add_module(child_path, file, Some(scope), &folders);
            } else {
                self.add_declared_file(child_path, child, folders);
            }
        }
    }

    fn add_declared_file(&mut self, path: Vec<&'a str>, module: &Child, folders: &ChildFolders) {
        for file in folders.possible_files(module) {
            if let Some((file, _)) = self.sources.get_key_value(&file)
                && !self.is_circular(&path, file)
            {
                let owns_folder = module.path_attribute.is_some() || file.ends_with("/mod.rs");
                self.add_file(path.clone(), file, owns_folder);
            }
        }
    }

    fn is_circular(&self, path: &[&str], file: &str) -> bool {
        self.modules
            .iter()
            .any(|module| module.file == file && path.starts_with(&module.path))
    }
}
