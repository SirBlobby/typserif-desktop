use serde::Serialize;
use std::path::Path;
use tauri::{AppHandle, State};

use crate::db::Store;
use crate::drive::workspace;

const MAX_MATCHES: usize = 500;
const MAX_FILE_BYTES: u64 = 2 * 1024 * 1024;
const MIN_QUERY_LENGTH: usize = 2;
const MAX_LINE_LENGTH: usize = 240;

#[derive(Serialize)]
pub struct FileMatch {
    file: String,
    line: String,
    line_number: usize,
    offset: usize,
}

fn folded(character: char) -> char {
    character.to_lowercase().next().unwrap_or(character)
}

fn match_columns(line: &str, query: &[char]) -> Vec<usize> {
    let characters: Vec<char> = line.chars().collect();
    let mut columns = Vec::new();
    let mut utf16_column = 0;
    let mut next_start = 0;
    for (index, character) in characters.iter().enumerate() {
        let is_match = index >= next_start
            && characters[index..].len() >= query.len()
            && characters[index..].iter().zip(query).all(|(found, wanted)| folded(*found) == *wanted);
        if is_match {
            columns.push(utf16_column);
            next_start = index + query.len();
        }
        utf16_column += character.len_utf16();
    }
    columns
}

fn find_in_text(file: &str, text: &str, query: &[char], matches: &mut Vec<FileMatch>) {
    let mut line_start = 0;
    for (index, line) in text.lines().enumerate() {
        for column in match_columns(line, query) {
            if matches.len() >= MAX_MATCHES {
                return;
            }
            matches.push(FileMatch {
                file: file.to_string(),
                line: line.trim_start().chars().take(MAX_LINE_LENGTH).collect(),
                line_number: index + 1,
                offset: line_start + column,
            });
        }
        line_start += line.encode_utf16().count() + 1;
    }
}

fn read_small_text(path: &Path) -> Option<String> {
    if std::fs::metadata(path).ok()?.len() > MAX_FILE_BYTES {
        return None;
    }
    std::fs::read_to_string(path).ok()
}

#[tauri::command(async)]
pub fn find_in_files(app: AppHandle, store: State<'_, Store>, path: String, query: String) -> Result<Vec<FileMatch>, String> {
    let query: Vec<char> = query.trim().chars().map(folded).collect();
    if query.len() < MIN_QUERY_LENGTH {
        return Ok(Vec::new());
    }
    let directory = workspace::workspace_path(&app, &store, &path)?;
    let mut matches = Vec::new();
    for file in workspace::collect_files(&directory)? {
        if matches.len() >= MAX_MATCHES {
            break;
        }
        if !workspace::is_text_file(&file) {
            continue;
        }
        if let Some(text) = read_small_text(&directory.join(&file)) {
            find_in_text(&file, &text, &query, &mut matches);
        }
    }
    Ok(matches)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn offsets(text: &str, query: &str) -> Vec<usize> {
        let query: Vec<char> = query.chars().map(folded).collect();
        let mut matches = Vec::new();
        find_in_text("main.typ", text, &query, &mut matches);
        matches.iter().map(|found| found.offset).collect()
    }

    #[test]
    fn offsets_count_utf16_units_and_single_line_breaks() {
        assert_eq!(offsets("one\r\nTwo two", "two"), vec![4, 8]);
        assert_eq!(offsets("\u{1F600} word", "WORD"), vec![3]);
    }

    #[test]
    fn matches_do_not_overlap() {
        assert_eq!(offsets("aaaa", "aa"), vec![0, 2]);
    }
}
