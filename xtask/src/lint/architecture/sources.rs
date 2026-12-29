use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use proc_macro2::LineColumn;

use super::files;
use super::scope::Scope;

/// Rust files by path relative to the repository root, with `/` separators.
pub(super) type Sources = BTreeMap<String, Result<Scope, String>>;

/// Loads whole top-level folders: crate roots and `#[path]` files can be outside `folders`.
pub(super) fn load(folders: &[&str]) -> Sources {
    folders
        .iter()
        .filter_map(|folder| folder.split('/').next())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .flat_map(|folder| load_folder(Path::new(folder), folder))
        .collect()
}

/// Errors of the files in at least one of `folders`.
pub(super) fn errors(sources: &Sources, folders: &[&str]) -> impl Iterator<Item = String> {
    sources
        .iter()
        .filter(|(file, _)| {
            folders
                .iter()
                .any(|folder| Path::new(file).starts_with(folder))
        })
        .filter_map(|(_, source)| source.as_ref().err().cloned())
}

/// Unreadable folders are ignored: `modules::load` reports them.
fn load_folder(folder: &Path, shown_folder: &str) -> Sources {
    let mut sources = Sources::new();
    for entry in fs::read_dir(folder).into_iter().flatten().flatten() {
        let name = entry.file_name();
        let path = entry.path();
        let shown_path = format!("{shown_folder}/{}", name.display());
        match entry.file_type() {
            _ if files::is_hidden(&name) => {}
            Ok(file_type) if file_type.is_dir() => sources.extend(load_folder(&path, &shown_path)),
            Ok(file_type) if file_type.is_file() && files::has_extension(&path, "rs") => {
                sources.insert(shown_path.clone(), load_file(&path, shown_path));
            }
            _ => {}
        }
    }
    sources
}

fn load_file(path: &Path, shown_path: String) -> Result<Scope, String> {
    let file = files::read(path, shown_path)?;
    Scope::parse(&file.content).map_err(|e| {
        let LineColumn { line, column } = error_start(&e, &file.content);
        format!("{}:{line}:{}: {e}", file.path, column + 1)
    })
}

/// `syn` gives an empty span at the start of the file for an unexpected end of file.
fn error_start(error: &syn::Error, content: &str) -> LineColumn {
    let span = error.span();
    if span.byte_range().is_empty() {
        LineColumn {
            line: content.lines().count(),
            column: content.lines().last().unwrap_or_default().chars().count(),
        }
    } else {
        span.start()
    }
}
