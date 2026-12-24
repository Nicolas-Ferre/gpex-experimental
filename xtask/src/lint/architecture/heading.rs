use super::layout::Section;

pub(super) fn path_error(section: &Section<'_>) -> Option<String> {
    let folder = section.folder;
    (!is_normalized_relative(folder)).then(|| {
        let message = format!(
            "invalid folder path `{folder}`: expected a normalized path relative to the repository root"
        );
        section.heading_error(&message)
    })
}

pub(super) fn duplicate_error(section: &Section<'_>) -> String {
    let message = format!("duplicate folder heading `{}`", section.folder);
    section.heading_error(&message)
}

fn is_normalized_relative(folder: &str) -> bool {
    folder
        .split('/')
        .all(|component| !matches!(component, "" | "." | "..") && !component.contains(':'))
}
