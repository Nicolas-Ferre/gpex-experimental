use super::layout::Section;

/// `earlier`: sections before `section`, in all checked files.
pub(super) fn error<'a>(
    section: &Section<'_>,
    mut earlier: impl Iterator<Item = &'a Section<'a>>,
) -> Option<String> {
    let folder = section.folder;
    let message = if !is_valid(folder) {
        format!("invalid folder path `{folder}`")
    } else if earlier.any(|earlier| earlier.folder == folder) {
        format!("duplicate folder heading `{folder}`")
    } else {
        return None;
    };
    Some(format!(
        "{}:{}: {message}",
        section.path, section.heading_line
    ))
}

/// Relative to the repository root, without `.`, `..` or trailing `/`.
fn is_valid(folder: &str) -> bool {
    folder
        .split('/')
        .all(|component| !matches!(component, "" | "." | ".."))
}
