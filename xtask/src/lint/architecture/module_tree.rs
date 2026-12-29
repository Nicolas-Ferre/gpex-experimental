use std::collections::HashSet;

use super::child_folders::ChildFolders;
use super::scope::{Child, Scope, UsePath};
use super::sources::Sources;

pub(super) struct Module<'a> {
    /// Names from the crate root, whose path is empty.
    path: Vec<&'a str>,
    pub(super) file: &'a str,
    pub(super) uses: &'a [UsePath],
}

/// Modules of a crate.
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

    /// Last modules reached by `use_path` from `module`, none for an external crate.
    pub(super) fn resolve(
        &self,
        module: &Module<'a>,
        use_path: &'a UsePath,
    ) -> impl Iterator<Item = &Module<'a>> {
        let mut segments = use_path.iter();
        let mut target = segments
            .next()
            .and_then(|segment| self.next_path(&module.path, segment));
        while let Some(next) = target
            .as_ref()
            .zip(segments.next())
            .and_then(|(path, segment)| self.next_path(path, segment))
        {
            target = Some(next);
        }
        self.modules
            .iter()
            .filter(move |module| target.as_ref() == Some(&module.path))
    }

    /// `None` when `segment` does not lead to a module.
    fn next_path(&self, path: &[&'a str], segment: &'a str) -> Option<Vec<&'a str>> {
        match segment {
            "crate" => Some(Vec::new()),
            "self" => Some(path.to_vec()),
            "super" => path.split_last().map(|(_, parent)| parent.to_vec()),
            name => {
                let child_path = [path, &[name]].concat();
                self.modules
                    .iter()
                    .any(|module| module.path == child_path)
                    .then_some(child_path)
            }
        }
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
        self.modules.push(Module {
            path: path.clone(),
            file,
            uses: scope.map_or(&[], |scope| &scope.uses),
        });
        if let Some(scope) = scope {
            self.add_children(
                &path,
                file,
                scope,
                &ChildFolders::of_file(file, owns_folder),
            );
        }
    }

    fn add_children(
        &mut self,
        path: &[&'a str],
        file: &'a str,
        scope: &'a Scope,
        folders: &ChildFolders,
    ) {
        for child in &scope.children {
            let child_path = [path, &[child.name.as_str()]].concat();
            if let Some(scope) = &child.inline_scope {
                self.modules.push(Module {
                    path: child_path.clone(),
                    file,
                    uses: &scope.uses,
                });
                self.add_children(&child_path, file, scope, &folders.of_inline_module(child));
            } else {
                self.add_declared_file(child_path, child, folders);
            }
        }
    }

    fn add_declared_file(&mut self, path: Vec<&'a str>, module: &Child, folders: &ChildFolders) {
        let sources = self.sources;
        for file in folders.possible_files(module) {
            if let Some((file, _)) = sources.get_key_value(&file)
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
