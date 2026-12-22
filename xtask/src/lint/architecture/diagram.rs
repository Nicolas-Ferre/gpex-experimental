use std::collections::HashSet;

use super::layout::Section;

const GRAPH_TYPES: &[&str] = &["graph", "flowchart"];
const DIRECTIONS: &[&str] = &["TB", "TD", "BT", "RL", "LR"];

enum Statement<'a> {
    Edge(&'a str, &'a str),
    Lone(&'a str),
}

impl<'a> Statement<'a> {
    fn parse(line: &'a str) -> Option<Self> {
        let statement = line.strip_prefix("  ")?;
        match statement.split_once(" --> ") {
            Some((from, to)) => {
                (is_module_name(from) && is_module_name(to)).then_some(Self::Edge(from, to))
            }
            None => is_module_name(statement).then_some(Self::Lone(statement)),
        }
    }
}

pub(super) fn errors(section: &Section<'_>) -> Vec<String> {
    let mut lines = section.diagram_lines();
    let has_header = lines.next().is_some_and(|(_, line)| is_header(line));
    let lines: Vec<_> = lines.filter(|(_, line)| !line.is_empty()).collect();
    let linked_modules = linked_modules(&lines);
    let mut previous_lines = HashSet::new();
    let header_error = (!has_header).then(|| (section.fence_line(), header_error()));
    let line_errors = lines.iter().filter_map(|&(number, line)| {
        let is_duplicate = !previous_lines.insert(line);
        Some((number, line_error(line, is_duplicate, &linked_modules)?))
    });
    header_error
        .into_iter()
        .chain(line_errors)
        .map(|(number, message)| format!("{}:{number}: {message}", section.path))
        .collect()
}

fn is_header(line: &str) -> bool {
    line.split_once(' ').is_some_and(|(graph_type, direction)| {
        GRAPH_TYPES.contains(&graph_type) && DIRECTIONS.contains(&direction)
    })
}

/// Repeated `-` are rejected because `a---b` is a Mermaid link.
fn is_module_name(name: &str) -> bool {
    name.split('-').all(|part| {
        !part.is_empty()
            && part
                .chars()
                .all(|char| char.is_alphanumeric() || char == '_')
    })
}

fn linked_modules<'a>(lines: &[(usize, &'a str)]) -> HashSet<&'a str> {
    lines
        .iter()
        .filter_map(|(_, line)| match Statement::parse(line)? {
            Statement::Edge(from, to) => Some([from, to]),
            Statement::Lone(_) => None,
        })
        .flatten()
        .collect()
}

fn header_error() -> String {
    format!(
        "expected `<type> <direction>` line after fence (type: {}, direction: {})",
        GRAPH_TYPES.join(" or "),
        DIRECTIONS.join(", ")
    )
}

fn line_error(line: &str, is_duplicate: bool, linked_modules: &HashSet<&str>) -> Option<String> {
    match Statement::parse(line) {
        None => Some(
            "expected `<module> --> <module>` or `<module>` line indented by two spaces".to_owned(),
        ),
        Some(_) if is_duplicate => Some(format!("duplicate diagram line `{}`", line.trim_start())),
        Some(Statement::Lone(module)) if linked_modules.contains(module) => {
            Some(format!("lone line for module `{module}` that has an edge"))
        }
        Some(_) => None,
    }
}
