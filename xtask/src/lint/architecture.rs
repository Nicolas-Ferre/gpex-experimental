use std::ffi::OsStr;
use std::fs::{self, DirEntry};
use std::io::ErrorKind;

use super::step::{Outcome, Step};

const FOLDER: &str = "doc/architecture";

pub(super) const STEP: Step = Step {
    name: "architecture",
    tool: None,
    run,
};

fn run() -> Outcome {
    let mut errors = Vec::new();
    let mut entries = folder_entries(&mut errors);
    entries.sort_by_key(DirEntry::path);
    errors.extend(entries.iter().filter_map(entry_error));
    Outcome {
        logs: errors.join("\n"),
        exit_code: u8::from(!errors.is_empty()),
    }
}

fn folder_entries(errors: &mut Vec<String>) -> Vec<DirEntry> {
    let entries = match fs::read_dir(FOLDER) {
        Ok(entries) => entries,
        Err(e) if e.kind() == ErrorKind::NotFound => return Vec::new(),
        Err(e) if e.kind() == ErrorKind::NotADirectory => {
            errors.push(format!("{FOLDER}: not a folder"));
            return Vec::new();
        }
        Err(e) => {
            errors.push(format!("{FOLDER}: {e}"));
            return Vec::new();
        }
    };
    entries
        .filter_map(|entry| {
            entry
                .map_err(|e| errors.push(format!("{FOLDER}: {e}")))
                .ok()
        })
        .collect()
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
