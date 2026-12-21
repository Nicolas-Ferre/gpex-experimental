mod heading;
mod markdown;

use std::ffi::OsStr;
use std::fs::{self, DirEntry};
use std::io::{self, ErrorKind};
use std::path::Path;

use super::step::{Outcome, Step};

const FOLDER: &str = "doc/architecture";
const UNCHECKED_FILE: &str = "README.md";

pub(super) const STEP: Step = Step {
    name: "architecture",
    tool: None,
    run,
};

fn run() -> Outcome {
    let errors: Vec<String> = match folder_entries() {
        Ok(entries) => entries.iter().flat_map(entry_errors).collect(),
        Err(e) => folder_error(&e).into_iter().collect(),
    };
    Outcome {
        logs: errors.join("\n"),
        exit_code: u8::from(!errors.is_empty()),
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

fn entry_errors(entry: &io::Result<DirEntry>) -> Vec<String> {
    match entry {
        Ok(entry) => listed_entry_errors(entry),
        Err(e) => vec![format!("{FOLDER}: {e}")],
    }
}

fn listed_entry_errors(entry: &DirEntry) -> Vec<String> {
    let name = entry.file_name();
    if is_hidden(&name) {
        return Vec::new();
    }
    let is_markdown = Path::new(&name)
        .extension()
        .is_some_and(|extension| extension == "md");
    let shown_path = format!("{FOLDER}/{}", name.display());
    match entry.file_type() {
        Ok(file_type) if file_type.is_symlink() => Vec::new(),
        Ok(file_type) if file_type.is_file() && name == UNCHECKED_FILE => Vec::new(),
        Ok(file_type) if file_type.is_file() && is_markdown => file_errors(&shown_path),
        Ok(_) => vec![format!("{shown_path}: not a `*.md` file")],
        Err(e) => vec![format!("{shown_path}: {e}")],
    }
}

fn is_hidden(name: &OsStr) -> bool {
    name.as_encoded_bytes().starts_with(b".")
}

fn file_errors(path: &str) -> Vec<String> {
    match fs::read_to_string(path) {
        Ok(content) => heading::errors(&markdown::headings(&content))
            .into_iter()
            .map(|(line, message)| format!("{path}:{line}: {message}"))
            .collect(),
        Err(e) => vec![format!("{path}: {e}")],
    }
}
