mod heading;
mod layout;

use std::ffi::OsStr;
use std::fs::{self, DirEntry};
use std::io::{self, ErrorKind};
use std::path::Path;

use super::step::{Outcome, Step};
use layout::Section;

const FOLDER: &str = "doc/architecture";
const README: &str = "README.md";

pub(super) const STEP: Step = Step {
    name: "architecture",
    tool: None,
    run,
};

struct File {
    path: String,
    content: String,
}

fn run() -> Outcome {
    let errors: Vec<String> = match folder_entries() {
        Ok(entries) => {
            let files: Vec<_> = entries
                .iter()
                .filter_map(checked_file)
                .map(|path| path.and_then(load))
                .collect();
            check(&files)
        }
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

/// `None` for an ignored entry.
fn checked_file(entry: &io::Result<DirEntry>) -> Option<Result<String, String>> {
    match entry {
        Ok(entry) => listed_checked_file(entry),
        Err(e) => Some(Err(format!("{FOLDER}: {e}"))),
    }
}

fn listed_checked_file(entry: &DirEntry) -> Option<Result<String, String>> {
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
        Ok(file_type) if file_type.is_file() && is_markdown => {
            (name != README).then_some(Ok(shown_path))
        }
        Ok(_) => Some(Err(format!("{shown_path}: not a `*.md` file"))),
        Err(e) => Some(Err(format!("{shown_path}: {e}"))),
    }
}

fn is_hidden(name: &OsStr) -> bool {
    name.as_encoded_bytes().starts_with(b".")
}

fn load(path: String) -> Result<File, String> {
    match fs::read_to_string(&path) {
        Ok(content) => Ok(File { path, content }),
        Err(e) => Err(format!("{path}: {e}")),
    }
}

fn check(files: &[Result<File, String>]) -> Vec<String> {
    let items: Vec<_> = files.iter().flat_map(file_items).collect();
    items
        .iter()
        .enumerate()
        .filter_map(|(index, item)| match item {
            Ok(section) => heading::error(section, items[..index].iter().flatten()),
            Err(e) => Some(e.clone()),
        })
        .collect()
}

/// Sections of the file, or its first error.
fn file_items(file: &Result<File, String>) -> Vec<Result<Section<'_>, String>> {
    let sections = file
        .as_ref()
        .map_err(Clone::clone)
        .and_then(|file| layout::sections(&file.path, &file.content));
    match sections {
        Ok(sections) => sections.into_iter().map(Ok).collect(),
        Err(e) => vec![Err(e)],
    }
}
