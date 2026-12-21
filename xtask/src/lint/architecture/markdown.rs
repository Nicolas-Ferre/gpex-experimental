const MIN_FENCE_LENGTH: usize = 3;
const MAX_ATX_LEVEL: usize = 6;
/// More is an indented code block.
const MAX_ATX_INDENT: usize = 3;

pub(super) enum Heading<'a> {
    Atx {
        indented: bool,
        level: usize,
        /// Without closing `#`s.
        text: &'a str,
        closed: bool,
    },
    Setext,
}

enum State {
    InCodeBlock(Fence),
    AfterParagraphLine,
    Other,
}

#[derive(Clone, Copy)]
struct Fence {
    char: char,
    length: usize,
}

/// Headings outside code blocks, with their 1-based line number (underline line for setext).
pub(super) fn headings(content: &str) -> Vec<(usize, Heading<'_>)> {
    let mut state = State::Other;
    content
        .lines()
        .enumerate()
        .filter_map(|(index, line)| {
            let heading;
            (state, heading) = scan(&state, line);
            heading.map(|heading| (index + 1, heading))
        })
        .collect()
}

fn scan<'a>(state: &State, line: &'a str) -> (State, Option<Heading<'a>>) {
    if let State::InCodeBlock(fence) = *state {
        return if fence.is_closed_by(line) {
            (State::Other, None)
        } else {
            (State::InCodeBlock(fence), None)
        };
    }
    if let Some(fence) = Fence::opened_by(line) {
        return (State::InCodeBlock(fence), None);
    }
    if let Some(heading) = atx_heading(line) {
        return (State::Other, Some(heading));
    }
    if matches!(state, State::AfterParagraphLine) && is_setext_underline(line) {
        return (State::Other, Some(Heading::Setext));
    }
    if is_paragraph_line(line) {
        (State::AfterParagraphLine, None)
    } else {
        (State::Other, None)
    }
}

impl Fence {
    fn opened_by(line: &str) -> Option<Self> {
        let line = line.trim_start();
        let char = line
            .chars()
            .next()
            .filter(|char| matches!(char, '`' | '~'))?;
        let info = line.trim_start_matches(char);
        let length = line.len() - info.len();
        let is_valid_info = char == '~' || !info.contains('`');
        (length >= MIN_FENCE_LENGTH && is_valid_info).then_some(Self { char, length })
    }

    fn is_closed_by(self, line: &str) -> bool {
        let line = line.trim();
        line.len() >= self.length && line.chars().all(|char| char == self.char)
    }
}

fn atx_heading(line: &str) -> Option<Heading<'_>> {
    let unindented = line.trim_start_matches(' ');
    let indent = line.len() - unindented.len();
    let rest = unindented.trim_start_matches('#');
    let level = unindented.len() - rest.len();
    let has_separator = rest.is_empty() || rest.starts_with([' ', '\t']);
    if indent > MAX_ATX_INDENT || !(1..=MAX_ATX_LEVEL).contains(&level) || !has_separator {
        return None;
    }
    let rest = rest.trim();
    let text = rest.trim_end_matches('#');
    let closed = text.len() < rest.len() && (text.is_empty() || text.ends_with([' ', '\t']));
    Some(Heading::Atx {
        indented: indent > 0,
        level,
        text: if closed { text.trim_end() } else { rest },
        closed,
    })
}

fn is_setext_underline(line: &str) -> bool {
    let line = line.trim();
    !line.is_empty()
        && (line.chars().all(|char| char == '=') || line.chars().all(|char| char == '-'))
}

/// Approximation: list items, blockquotes and thematic breaks cannot be followed by a setext
/// underline.
fn is_paragraph_line(line: &str) -> bool {
    let line = line.trim_start();
    !line.is_empty() && !line.starts_with('>') && !is_list_item(line) && !is_setext_underline(line)
}

fn is_list_item(line: &str) -> bool {
    let after_number = line.trim_start_matches(|char: char| char.is_ascii_digit());
    let after_marker = if after_number.len() < line.len() {
        after_number.strip_prefix(['.', ')'])
    } else {
        line.strip_prefix(['-', '*', '+'])
    };
    after_marker.is_some_and(|rest| rest.is_empty() || rest.starts_with([' ', '\t']))
}
