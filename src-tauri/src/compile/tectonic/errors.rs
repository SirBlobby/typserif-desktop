use std::path::Path;

use super::job::safe_relative_path;
use super::Files;
use crate::compile::diagnostics::Diagnostic;

const ERROR_PREFIX: &str = "error: ";
const GENERIC_MESSAGES: &[&str] = &[
    "something bad happened inside",
    "the XeTeX engine had an unrecoverable error",
    "halted on potentially-recoverable error",
    "the BibTeX engine had an unrecoverable error",
];
const SOURCE_EXTENSIONS: &[&str] = &[".tex", ".sty", ".cls", ".bib", ".ltx", ".bbl", ".aux"];

fn project_path(entry_folder: &Path, reported: &str) -> Option<String> {
    let relative = safe_relative_path(reported)?;
    let joined = safe_relative_path(&entry_folder.join(relative).to_string_lossy().replace('\\', "/"))?;
    Some(joined.to_string_lossy().replace('\\', "/"))
}

fn line_start(text: &str, line: usize) -> Option<usize> {
    let before: usize = text.split_inclusive('\n').take(line.checked_sub(1)?).map(|part| part.encode_utf16().count()).sum();
    (text.split('\n').count() >= line).then_some(before)
}

fn located_error(entry_folder: &Path, text: &str, files: &Files) -> Option<Diagnostic> {
    let mut parts = text.splitn(3, ':');
    let file = parts.next()?;
    let line = parts.next()?.trim().parse::<usize>().ok()?;
    let message = parts.next()?.trim().trim_start_matches('!').trim();
    if !SOURCE_EXTENSIONS.iter().any(|extension| file.to_lowercase().ends_with(extension)) {
        return None;
    }
    let path = project_path(entry_folder, file).filter(|path| files.contains_key(path));
    let offset = path
        .as_ref()
        .and_then(|path| files.get(path))
        .and_then(|bytes| line_start(&String::from_utf8_lossy(bytes), line));
    Some(Diagnostic { file: path, line: Some(line), column: offset.map(|_| 1), offset, ..Diagnostic::error(message.to_string()) })
}

pub fn parse_errors(output: &str, entrypoint: &str, files: &Files) -> Vec<Diagnostic> {
    let entry_folder = Path::new(entrypoint).parent().unwrap_or(Path::new(""));
    let mut errors: Vec<Diagnostic> = Vec::new();
    for line in output.lines() {
        let Some(text) = line.strip_prefix(ERROR_PREFIX).map(str::trim) else { continue };
        if text.is_empty() || GENERIC_MESSAGES.iter().any(|generic| text.starts_with(generic)) {
            continue;
        }
        let error = located_error(entry_folder, text, files).unwrap_or_else(|| Diagnostic::error(text.to_string()));
        if !errors.iter().any(|known| known.message == error.message && known.line == error.line) {
            errors.push(error);
        }
    }
    if errors.is_empty() {
        errors.push(Diagnostic::error("LaTeX could not compile this document".to_string()));
    }
    errors
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn errors_point_at_the_reported_line() {
        let files = Files::from([("main.tex".to_string(), b"one\ntwo\nthree".to_vec())]);
        let errors = parse_errors("error: main.tex:3: Undefined control sequence\nerror: halted on potentially-recoverable error", "main.tex", &files);
        assert_eq!(errors.len(), 1);
        assert_eq!((errors[0].file.as_deref(), errors[0].line, errors[0].offset), (Some("main.tex"), Some(3), Some(8)));
    }
}
