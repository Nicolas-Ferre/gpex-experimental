use std::ffi::OsStr;
use std::fs::{self, DirEntry};
use std::io::{self, ErrorKind};
use std::path::Path;

use super::step::{Outcome, Step};

const FOLDER: &str = "doc/architecture";

pub(super) const STEP: Step = Step {
    name: "architecture",
    tool: None,
    run,
};

fn run() -> Outcome {
    let errors: Vec<String> = match folder_entries() {
        Ok(entries) => entries.iter().filter_map(entry_error).collect(),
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

fn entry_error(entry: &io::Result<DirEntry>) -> Option<String> {
    match entry {
        Ok(entry) => listed_entry_error(entry),
        Err(e) => Some(format!("{FOLDER}: {e}")),
    }
}

fn listed_entry_error(entry: &DirEntry) -> Option<String> {
    let name = entry.file_name();
    if is_hidden(&name) {
        return None;
    }
    let is_markdown = Path::new(&name)
        .extension()
        .is_some_and(|extension| extension == "md");
    let shown_path = format!("{FOLDER}/{}", name.display());
    match entry.file_type() {
        Ok(file_type) if file_type.is_symlink() => None,
        Ok(file_type) if file_type.is_file() && is_markdown => None,
        Ok(_) => Some(format!("{shown_path}: not a `*.md` file")),
        Err(e) => Some(format!("{shown_path}: {e}")),
    }
}

fn is_hidden(name: &OsStr) -> bool {
    name.as_encoded_bytes().starts_with(b".")
}
