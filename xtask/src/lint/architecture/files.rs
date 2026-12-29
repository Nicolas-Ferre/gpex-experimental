use std::ffi::OsStr;
use std::fs::{self, DirEntry};
use std::io::{self, ErrorKind};
use std::path::Path;

const FOLDER: &str = "doc/architecture";
const README: &str = "README.md";

pub(super) struct File {
    pub(super) path: String,
    pub(super) content: String,
}

pub(super) fn load() -> Vec<Result<File, String>> {
    match folder_entries() {
        Ok(entries) => entries.iter().filter_map(checked_file).collect(),
        Err(e) => folder_error(&e).map(Err).into_iter().collect(),
    }
}

/// Sorted by path, unreadable entries first.
fn folder_entries() -> io::Result<Vec<io::Result<DirEntry>>> {
    let mut entries: Vec<_> = fs::read_dir(FOLDER)?.collect();
    entries.sort_by_cached_key(|entry| entry.as_ref().ok().map(DirEntry::path));
    Ok(entries)
}

/// No diagram is required.
fn folder_error(error: &io::Error) -> Option<String> {
    match error.kind() {
        ErrorKind::NotFound | ErrorKind::NotADirectory if fs::metadata(FOLDER).is_err() => None,
        ErrorKind::NotADirectory => Some(format!("{FOLDER}: not a folder")),
        _ => Some(format!("{FOLDER}: {error}")),
    }
}

/// `None` for an ignored entry.
fn checked_file(entry: &io::Result<DirEntry>) -> Option<Result<File, String>> {
    match entry {
        Ok(entry) => listed_checked_file(entry),
        Err(e) => Some(Err(format!("{FOLDER}: {e}"))),
    }
}

fn listed_checked_file(entry: &DirEntry) -> Option<Result<File, String>> {
    let name = entry.file_name();
    if is_hidden(&name) {
        return None;
    }
    let is_markdown = has_extension(Path::new(&name), "md");
    let shown_path = format!("{FOLDER}/{}", name.display());
    match entry.file_type() {
        Ok(file_type) if file_type.is_symlink() => None,
        Ok(file_type) if file_type.is_file() && is_markdown => {
            (name != README).then(|| read(&entry.path(), shown_path))
        }
        Ok(_) => Some(Err(format!("{shown_path}: not a `*.md` file"))),
        Err(e) => Some(Err(format!("{shown_path}: {e}"))),
    }
}

pub(super) fn is_hidden(name: &OsStr) -> bool {
    name.as_encoded_bytes().starts_with(b".")
}

pub(super) fn has_extension(path: &Path, extension: &str) -> bool {
    path.extension().is_some_and(|actual| actual == extension)
}

/// `shown_path` only for display: `path` keeps non-UTF-8 names readable.
pub(super) fn read(path: &Path, shown_path: String) -> Result<File, String> {
    match fs::read_to_string(path) {
        Ok(content) => Ok(File {
            path: shown_path,
            content,
        }),
        Err(e) if e.kind() == ErrorKind::InvalidData => {
            Err(format!("{shown_path}: not valid UTF-8"))
        }
        Err(e) => Err(format!("{shown_path}: {e}")),
    }
}
