use super::layout::Section;

/// `is_duplicate`: the folder has a heading earlier, in any checked file.
pub(super) fn error(section: &Section<'_>, is_duplicate: bool) -> Option<String> {
    let folder = section.folder;
    let message = if folder.is_empty() {
        "empty folder path".to_owned()
    } else if !is_normalized_relative(folder) {
        format!(
            "invalid folder path `{folder}`: expected a normalized path relative to the repository root"
        )
    } else if is_duplicate {
        format!("duplicate folder heading `{folder}`")
    } else {
        return None;
    };
    Some(format!(
        "{}:{}: {message}",
        section.path, section.heading_line
    ))
}

fn is_normalized_relative(folder: &str) -> bool {
    folder
        .split('/')
        .all(|component| !matches!(component, "" | "." | "..") && !component.contains(':'))
}
