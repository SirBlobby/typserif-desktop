use serde::Serialize;
use std::ops::Range;
use typst::diag::SourceDiagnostic;
use typst::{World, WorldExt};

use crate::compile::world::{project_path, ProjectWorld};

const OUTSIDE_PROJECT_FILE: &str = "@package";
const CONTEXT_LENGTH: usize = 60;

#[derive(Serialize, Clone)]
pub struct CodeExcerpt {
    pub before: String,
    pub marked: String,
    pub after: String,
}

#[derive(Serialize, Clone, Default)]
pub struct Diagnostic {
    pub message: String,
    pub severity: String,
    pub file: Option<String>,
    pub line: Option<usize>,
    pub column: Option<usize>,
    pub offset: Option<usize>,
    pub excerpt: Option<CodeExcerpt>,
    pub hints: Vec<String>,
}

impl Diagnostic {
    pub fn error(message: String) -> Self {
        Self { message, severity: "error".to_string(), ..Default::default() }
    }
}

fn last_characters(text: &str, count: usize) -> String {
    let skipped = text.chars().count().saturating_sub(count);
    text.chars().skip(skipped).collect()
}

fn excerpt(text: &str, range: &Range<usize>) -> CodeExcerpt {
    let line_start = text[..range.start].rfind('\n').map_or(0, |index| index + 1);
    let line_end = text[range.start..].find('\n').map_or(text.len(), |index| range.start + index);
    let marked_end = range.end.clamp(range.start, line_end);
    CodeExcerpt {
        before: last_characters(&text[line_start..range.start], CONTEXT_LENGTH).trim_start().to_string(),
        marked: text[range.start..marked_end].to_string(),
        after: text[marked_end..line_end].chars().take(CONTEXT_LENGTH).collect(),
    }
}

fn add_location(diagnostic: &mut Diagnostic, text: &str, range: &Range<usize>) {
    let Some(before) = text.get(..range.start) else {
        return;
    };
    let line_start = before.rfind('\n').map_or(0, |index| index + 1);
    diagnostic.line = Some(before.matches('\n').count() + 1);
    diagnostic.column = Some(before[line_start..].encode_utf16().count() + 1);
    diagnostic.offset = Some(before.encode_utf16().count());
    diagnostic.excerpt = text.is_char_boundary(range.end.min(text.len())).then(|| excerpt(text, range));
}

pub fn collect(world: &ProjectWorld, locatable: bool, problems: impl IntoIterator<Item = SourceDiagnostic>) -> Vec<Diagnostic> {
    problems
        .into_iter()
        .map(|problem| {
            let mut diagnostic = Diagnostic {
                message: problem.message.to_string(),
                severity: format!("{:?}", problem.severity).to_lowercase(),
                hints: problem.hints.iter().map(|hint| hint.v.to_string()).collect(),
                ..Default::default()
            };
            let Some(id) = problem.span.id().filter(|_| locatable) else {
                return diagnostic;
            };
            let Some(path) = project_path(id) else {
                diagnostic.file = Some(OUTSIDE_PROJECT_FILE.to_string());
                return diagnostic;
            };
            diagnostic.file = Some(path);
            if let (Some(range), Ok(source)) = (world.range(problem.span), world.source(id)) {
                add_location(&mut diagnostic, source.text(), &range);
            }
            diagnostic
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn locations_use_the_line_that_has_the_error() {
        let text = "= Title\n  Caf\u{e9} #missing here\nend";
        let start = text.find("missing").unwrap();
        let mut diagnostic = Diagnostic::error("unknown variable".to_string());
        add_location(&mut diagnostic, text, &(start..start + "missing".len()));
        assert_eq!((diagnostic.line, diagnostic.column), (Some(2), Some(9)));
        let excerpt = diagnostic.excerpt.unwrap();
        assert_eq!((excerpt.before.as_str(), excerpt.marked.as_str(), excerpt.after.as_str()), ("Caf\u{e9} #", "missing", " here"));
    }

    #[test]
    fn errors_over_several_lines_stop_at_the_first() {
        let shown = excerpt("#table(\n  1,\n)", &(1..14));
        assert_eq!((shown.before.as_str(), shown.marked.as_str(), shown.after.as_str()), ("#", "table(", ""));
    }
}
