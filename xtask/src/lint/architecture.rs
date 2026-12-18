use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use super::step::{Outcome, Step};

const FOLDER: &str = "doc/architecture";

pub(super) const STEP: Step = Step {
    name: "architecture",
    tool: None,
    run,
};

fn run() -> Outcome {
    let errors = entry_errors().unwrap_or_else(|error| vec![error]);
    Outcome {
        logs: errors.join("\n"),
        exit_code: u8::from(!errors.is_empty()),
    }
}

fn entry_errors() -> Result<Vec<String>, String> {
    let folder_error = |e| format!("{FOLDER}: {e}");
    let entries = match fs::read_dir(FOLDER) {
        Ok(entries) => entries,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(folder_error(e)),
    };
    let mut errors = Vec::new();
    for entry in entries {
        let path = entry.map_err(folder_error)?.path();
        if !is_hidden(&path) && !is_markdown_file(&path) {
            errors.push(format!("{}: not a `*.md` file", path.display()));
        }
    }
    errors.sort();
    Ok(errors)
}

fn is_hidden(path: &Path) -> bool {
    path.file_name()
        .is_some_and(|name| name.as_encoded_bytes().starts_with(b"."))
}

fn is_markdown_file(path: &Path) -> bool {
    path.extension().is_some_and(|extension| extension == "md") && path.is_file()
}
