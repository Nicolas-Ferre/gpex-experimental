use std::ffi::OsStr;
use std::fs::{self, DirEntry};
use std::io::{self, ErrorKind};

use super::step::{Outcome, Step};

const FOLDER: &str = "doc/architecture";

pub(super) const STEP: Step = Step {
    name: "architecture",
    tool: None,
    run,
};

fn run() -> Outcome {
    let (mut entries, mut errors) = folder_entries();
    entries.sort_by_key(DirEntry::path);
    errors.extend(entries.iter().filter_map(entry_error));
    Outcome {
        logs: errors.join("\n"),
        exit_code: u8::from(!errors.is_empty()),
    }
}

/// Returns the readable entries, then the read errors.
fn folder_entries() -> (Vec<DirEntry>, Vec<String>) {
    let read_dir = match fs::read_dir(FOLDER) {
        Ok(read_dir) => read_dir,
        Err(e) => return (Vec::new(), folder_error(&e).into_iter().collect()),
    };
    let mut entries = Vec::new();
    let mut errors = Vec::new();
    for entry in read_dir {
        match entry {
            Ok(entry) => entries.push(entry),
            Err(e) => errors.push(format!("{FOLDER}: {e}")),
        }
    }
    (entries, errors)
}

/// A missing folder is not an error.
fn folder_error(error: &io::Error) -> Option<String> {
    match error.kind() {
        ErrorKind::NotFound => None,
        ErrorKind::NotADirectory => Some(format!("{FOLDER}: not a folder")),
        _ => Some(format!("{FOLDER}: {error}")),
    }
}

fn entry_error(entry: &DirEntry) -> Option<String> {
    let path = entry.path();
    let is_markdown = path.extension().is_some_and(|extension| extension == "md");
    match entry.file_type() {
        _ if is_hidden(&entry.file_name()) => None,
        Ok(file_type) if file_type.is_symlink() => None,
        Ok(file_type) if file_type.is_file() && is_markdown => None,
        Ok(_) => Some(format!("{}: not a `*.md` file", path.display())),
        Err(e) => Some(format!("{}: {e}", path.display())),
    }
}

fn is_hidden(name: &OsStr) -> bool {
    name.as_encoded_bytes().starts_with(b".")
}
