use super::scope::Child;

/// Folders in which the files of child modules are searched.
pub(super) struct ChildFolders {
    by_name: String,
    by_path_attribute: String,
}

impl ChildFolders {
    /// `owns_folder`: whether child modules are next to `file`, not in a folder named by its stem.
    pub(super) fn of_file(file: &str, owns_folder: bool) -> Self {
        let parent = join(file, "..");
        Self {
            by_name: if owns_folder {
                parent.clone()
            } else {
                file.strip_suffix(".rs").unwrap_or(file).to_owned()
            },
            by_path_attribute: parent,
        }
    }

    pub(super) fn of_inline_module(&self, module: &Child) -> Self {
        let folder = match &module.path_attribute {
            Some(path) => join(&self.by_path_attribute, path),
            None => join(&self.by_name, &module.name),
        };
        Self {
            by_name: folder.clone(),
            by_path_attribute: folder,
        }
    }

    pub(super) fn possible_files(&self, module: &Child) -> Vec<String> {
        match &module.path_attribute {
            Some(path) => vec![join(&self.by_path_attribute, path)],
            None => ["", "/mod"]
                .map(|suffix| format!("{}/{}{suffix}.rs", self.by_name, module.name))
                .to_vec(),
        }
    }
}

fn join(folder: &str, relative_path: &str) -> String {
    let mut components: Vec<_> = folder.split('/').collect();
    for component in relative_path.split('/') {
        match component {
            "" | "." => {}
            ".." => {
                components.pop();
            }
            name => components.push(name),
        }
    }
    components.join("/")
}
