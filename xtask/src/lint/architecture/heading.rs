use super::markdown::Heading;

const FOLDER_LEVEL: usize = 2;

/// Errors with their line number.
pub(super) fn errors(headings: &[(usize, Heading<'_>)]) -> Vec<(usize, &'static str)> {
    headings
        .iter()
        .filter_map(|(line, heading)| error(heading).map(|message| (*line, message)))
        .collect()
}

fn error(heading: &Heading<'_>) -> Option<&'static str> {
    match *heading {
        Heading::Setext => Some("setext heading"),
        Heading::Atx { indented: true, .. } => Some("heading with leading spaces"),
        Heading::Atx { closed: true, .. } => Some("heading with closing `#`s"),
        Heading::Atx { level, text, .. } if level == FOLDER_LEVEL && !is_folder(text) => {
            Some("`##` heading is not a folder heading")
        }
        Heading::Atx { .. } => None,
    }
}

/// One inline code span holding a relative path without `.`, `..` or trailing `/`.
fn is_folder(text: &str) -> bool {
    text.strip_prefix('`')
        .and_then(|text| text.strip_suffix('`'))
        .is_some_and(|path| {
            !path.contains('`')
                && path
                    .split('/')
                    .all(|segment| !matches!(segment, "" | "." | ".."))
        })
}
