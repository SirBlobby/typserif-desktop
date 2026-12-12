use serde::Serialize;
use std::path::Path;
use tauri::{AppHandle, State};

use crate::db::Store;
use crate::drive::workspace::{self, BrowseEntry};

const MAX_ENTRIES: usize = 5000;
const MAX_DEPTH: usize = 12;
const MAX_MATCHES: usize = 200;
const MAX_TEXT_BYTES: u64 = 2 * 1024 * 1024;
const MIN_QUERY_LENGTH: usize = 2;
const SNIPPET_BEFORE: usize = 40;
const SNIPPET_LENGTH: usize = 180;

#[derive(Serialize)]
pub struct TextMatch {
    target: String,
    file: Option<String>,
    snippet: String,
    match_count: usize,
}

fn entries_below(app: &AppHandle, store: &Store, start: &str) -> Vec<BrowseEntry> {
    let mut entries = Vec::new();
    let mut pending = vec![(start.to_string(), 0)];
    while let Some((folder, depth)) = pending.pop() {
        let Ok(found) = workspace::browse(app, store, &folder) else {
            continue;
        };
        for entry in found {
            if entries.len() >= MAX_ENTRIES {
                return entries;
            }
            if entry.kind == "folder" && depth < MAX_DEPTH {
                pending.push((entry.path.clone(), depth + 1));
            }
            entries.push(entry);
        }
    }
    entries
}

fn search_roots(store: &Store, folder: Option<String>) -> Vec<String> {
    if let Some(folder) = folder {
        return vec![folder];
    }
    let shortcuts = store.shortcuts().unwrap_or_default();
    std::iter::once(String::new())
        .chain(shortcuts.into_iter().filter(|shortcut| shortcut.available).map(|shortcut| shortcut.browse_path))
        .collect()
}

fn entries_everywhere(app: &AppHandle, store: &Store, folder: Option<String>) -> Vec<BrowseEntry> {
    let mut entries = Vec::new();
    for root in search_roots(store, folder) {
        let remaining = MAX_ENTRIES.saturating_sub(entries.len());
        entries.extend(entries_below(app, store, &root).into_iter().take(remaining));
    }
    entries
}

fn snippet(line: &str, lowercase_query: &str) -> String {
    let line = line.trim();
    let lowercase_line = line.to_lowercase();
    let position = lowercase_line
        .find(lowercase_query)
        .map_or(0, |index| lowercase_line[..index].chars().count());
    line.chars().skip(position.saturating_sub(SNIPPET_BEFORE)).take(SNIPPET_LENGTH).collect()
}

fn find_text(path: &Path, lowercase_query: &str) -> Option<(String, usize)> {
    if std::fs::metadata(path).ok()?.len() > MAX_TEXT_BYTES {
        return None;
    }
    let text = std::fs::read_to_string(path).ok()?;
    let mut first_line = None;
    let mut match_count = 0;
    for line in text.lines() {
        let found = line.to_lowercase().matches(lowercase_query).count();
        if found > 0 && first_line.is_none() {
            first_line = Some(snippet(line, lowercase_query));
        }
        match_count += found;
    }
    first_line.map(|line| (line, match_count))
}

fn project_files(app: &AppHandle, store: &Store, path: &str) -> Vec<(String, std::path::PathBuf)> {
    let Ok(directory) = workspace::workspace_path(app, store, path) else {
        return Vec::new();
    };
    workspace::collect_files(&directory)
        .unwrap_or_default()
        .into_iter()
        .filter(|file| workspace::is_text_file(file))
        .map(|file| (file.clone(), directory.join(file)))
        .collect()
}

#[tauri::command(async)]
pub fn search_entries(app: AppHandle, store: State<'_, Store>, folder: Option<String>) -> Vec<BrowseEntry> {
    entries_everywhere(&app, &store, folder)
}

#[tauri::command(async)]
pub fn search_text(app: AppHandle, store: State<'_, Store>, folder: Option<String>, query: String) -> Vec<TextMatch> {
    let query = query.trim().to_lowercase();
    if query.chars().count() < MIN_QUERY_LENGTH {
        return Vec::new();
    }

    let mut matches = Vec::new();
    for entry in entries_everywhere(&app, &store, folder) {
        let files: Vec<(Option<String>, std::path::PathBuf)> = match entry.kind.as_str() {
            "project" => project_files(&app, &store, &entry.path).into_iter().map(|(file, path)| (Some(file), path)).collect(),
            "document" => workspace::workspace_path(&app, &store, &entry.path).map(|path| vec![(None, path)]).unwrap_or_default(),
            _ => continue,
        };
        for (file, path) in files {
            if let Some((snippet, match_count)) = find_text(&path, &query) {
                matches.push(TextMatch { target: entry.path.clone(), file, snippet, match_count });
            }
            if matches.len() >= MAX_MATCHES {
                return matches;
            }
        }
    }
    matches
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snippets_start_shortly_before_the_match() {
        assert_eq!(snippet("  The Quick fox", "quick"), "The Quick fox");
        let long_line = format!("{}Needle here", "a ".repeat(100));
        assert!(snippet(&long_line, "needle").starts_with(&"a ".repeat(SNIPPET_BEFORE / 2)));
        assert!(snippet(&long_line, "needle").ends_with("Needle here"));
    }
}
