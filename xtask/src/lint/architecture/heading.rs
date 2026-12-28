use super::layout::{LineError, Section};

pub(super) fn path_error(section: &Section<'_>) -> Option<LineError> {
    let folder = section.folder;
    (!is_normalized_relative(folder)).then(|| {
        section.heading_error(format!(
            "invalid folder path `{folder}`: expected a normalized path relative to the repository root"
        ))
    })
}

pub(super) fn duplicate_error(section: &Section<'_>) -> LineError {
    section.heading_error(format!("duplicate folder heading `{}`", section.folder))
}

fn is_normalized_relative(folder: &str) -> bool {
    folder
        .split('/')
        .all(|component| !matches!(component, "" | "." | "..") && !component.contains(':'))
}
