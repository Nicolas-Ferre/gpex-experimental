use std::collections::BTreeSet;
use std::fs::{self, DirEntry};
use std::io::{self, ErrorKind};
use std::path::Path;

use super::files;

pub(super) fn load(folder: &str) -> Result<BTreeSet<String>, String> {
    match names(Path::new(folder)) {
        Ok(names) if names.is_empty() => Err(format!("folder `{folder}` has no module")),
        Ok(names) => Ok(names),
        Err(e) if matches!(e.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) => {
            Err(format!("folder `{folder}` not found"))
        }
        Err(e) => Err(format!("folder `{folder}`: {e}")),
    }
}

fn names(folder: &Path) -> io::Result<BTreeSet<String>> {
    let mut names = BTreeSet::new();
    for entry in fs::read_dir(folder)? {
        names.extend(name(&entry?)?);
    }
    Ok(names)
}

/// `None` for an ignored entry.
fn name(entry: &DirEntry) -> io::Result<Option<String>> {
    if files::is_hidden(&entry.file_name()) {
        return Ok(None);
    }
    let path = entry.path();
    let file_type = entry.file_type()?;
    let is_rust = path.extension().is_some_and(|extension| extension == "rs");
    let name = if file_type.is_file() && is_rust {
        path.file_stem()
    } else if file_type.is_dir() && !names(&path)?.is_empty() {
        path.file_name()
    } else {
        None
    };
    Ok(name.map(|name| name.to_string_lossy().into_owned()))
}
