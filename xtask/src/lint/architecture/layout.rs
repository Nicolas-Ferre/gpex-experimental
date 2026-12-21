const FENCE: &str = "```mermaid";
const CLOSING_FENCE: &str = "```";

pub(super) struct Section<'a> {
    pub(super) path: &'a str,
    pub(super) heading_line: usize,
    pub(super) folder: &'a str,
}

#[derive(Clone, Copy, PartialEq)]
enum Expected {
    Title,
    TitleBlank,
    Heading,
    HeadingBlank,
    Fence,
    Diagram,
    SectionEnd,
}

impl Expected {
    /// `None` when `line` is not the expected one.
    fn next(self, line: &str) -> Option<Self> {
        match self {
            Self::Title => line
                .strip_prefix("# ")
                .is_some_and(|title| !title.is_empty())
                .then_some(Self::TitleBlank),
            Self::TitleBlank | Self::SectionEnd => line.is_empty().then_some(Self::Heading),
            Self::Heading => folder(line).map(|_| Self::HeadingBlank),
            Self::HeadingBlank => line.is_empty().then_some(Self::Fence),
            Self::Fence => (line == FENCE).then_some(Self::Diagram),
            Self::Diagram if line == CLOSING_FENCE => Some(Self::SectionEnd),
            Self::Diagram => Some(Self::Diagram),
        }
    }

    fn description(self) -> &'static str {
        match self {
            Self::Title => "# <title>",
            Self::TitleBlank | Self::HeadingBlank | Self::SectionEnd => "blank",
            Self::Heading => "## `<folder>`",
            Self::Fence => FENCE,
            Self::Diagram => CLOSING_FENCE,
        }
    }
}

/// Error: first line not matching the layout, or last line when the file ends too early.
pub(super) fn sections<'a>(path: &'a str, content: &'a str) -> Result<Vec<Section<'a>>, String> {
    let error = |line: usize, expected: Expected| {
        format!("{path}:{line}: expected {} line", expected.description())
    };
    let mut expected = Expected::Title;
    let mut sections = Vec::new();
    for (index, line) in content.lines().enumerate() {
        let next = expected
            .next(line)
            .ok_or_else(|| error(index + 1, expected))?;
        if let (Expected::Heading, Some(folder)) = (expected, folder(line)) {
            sections.push(Section {
                path,
                heading_line: index + 1,
                folder,
            });
        }
        expected = next;
    }
    if expected != Expected::SectionEnd {
        let line = content.lines().count().max(1);
        return Err(format!("{}, found end of file", error(line, expected)));
    }
    Ok(sections)
}

fn folder(line: &str) -> Option<&str> {
    line.strip_prefix("## `")?.strip_suffix('`')
}
