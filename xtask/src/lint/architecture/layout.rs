const FENCE: &str = "```mermaid";
const CLOSING_FENCE: &str = "```";
const HEADING_TO_FENCE_LINES: usize = 2;

pub(super) struct LineError {
    pub(super) line: usize,
    pub(super) message: String,
}

pub(super) struct DiagramLine<'a> {
    pub(super) number: usize,
    pub(super) text: &'a str,
}

pub(super) struct Section<'a> {
    path: &'a str,
    heading_line: usize,
    pub(super) folder: &'a str,
    content: &'a str,
}

impl<'a> Section<'a> {
    pub(super) fn fence_line(&self) -> usize {
        self.heading_line + HEADING_TO_FENCE_LINES
    }

    pub(super) fn diagram_lines(&self) -> impl Iterator<Item = DiagramLine<'a>> {
        (1..)
            .zip(self.content.lines())
            .skip(self.fence_line())
            .take_while(|(_, line)| *line != CLOSING_FENCE)
            .map(|(number, text)| DiagramLine { number, text })
    }

    pub(super) fn heading_error(&self, message: String) -> LineError {
        LineError {
            line: self.heading_line,
            message,
        }
    }

    pub(super) fn error(&self, error: &LineError) -> String {
        format!("{}:{}: {}", self.path, error.line, error.message)
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Expected<'a> {
    Title,
    TitleBlank,
    Heading,
    HeadingBlank(&'a str),
    Fence,
    Diagram,
    SectionEnd,
}

impl<'a> Expected<'a> {
    /// `None` when `line` is not the expected one.
    fn next(self, line: &'a str) -> Option<Self> {
        match self {
            Self::Title => line
                .strip_prefix("# ")
                .is_some_and(|title| !title.is_empty())
                .then_some(Self::TitleBlank),
            Self::TitleBlank | Self::SectionEnd => line.is_empty().then_some(Self::Heading),
            Self::Heading => folder(line).map(Self::HeadingBlank),
            Self::HeadingBlank(_) => line.is_empty().then_some(Self::Fence),
            Self::Fence => (line == FENCE).then_some(Self::Diagram),
            Self::Diagram if line == CLOSING_FENCE => Some(Self::SectionEnd),
            Self::Diagram => Some(Self::Diagram),
        }
    }

    fn description(self) -> &'static str {
        match self {
            Self::Title => "# <title>",
            Self::TitleBlank | Self::HeadingBlank(_) | Self::SectionEnd => "blank",
            Self::Heading => "## `<folder>`",
            Self::Fence => FENCE,
            Self::Diagram => CLOSING_FENCE,
        }
    }
}

pub(super) fn sections<'a>(path: &'a str, content: &'a str) -> Result<Vec<Section<'a>>, String> {
    let error = |line: usize, expected: Expected<'_>| {
        format!("{path}:{line}: expected {} line", expected.description())
    };
    let mut expected = Expected::Title;
    let mut sections = Vec::new();
    let mut last_line = 1;
    for (number, line) in (1..).zip(content.lines()) {
        expected = expected.next(line).ok_or_else(|| error(number, expected))?;
        if let Expected::HeadingBlank(folder) = expected {
            sections.push(Section {
                path,
                heading_line: number,
                folder,
                content,
            });
        }
        last_line = number;
    }
    if expected != Expected::SectionEnd {
        return Err(format!("{}, found end of file", error(last_line, expected)));
    }
    Ok(sections)
}

fn folder(line: &str) -> Option<&str> {
    line.strip_prefix("## `")?.strip_suffix('`')
}
