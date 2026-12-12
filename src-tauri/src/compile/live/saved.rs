use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};
use typst_layout::PagedDocument;

use super::drawing;
use crate::compile::compiler::{extract_stats, svg_options, DocumentStats};
use crate::db::Store;
use crate::drive::workspace;

const MAX_PAGES: usize = 100;
const MAX_BYTES: usize = 10 * 1024 * 1024;

#[derive(Serialize, Deserialize)]
pub struct SavedPreview {
    pub pages: Vec<String>,
    pub stats: DocumentStats,
}

fn within_limit(pages: Vec<String>) -> Vec<String> {
    let mut total_bytes = 0;
    pages
        .into_iter()
        .take_while(|page| {
            total_bytes += page.len();
            total_bytes <= MAX_BYTES
        })
        .collect()
}

pub fn load(app: &AppHandle, path: &str, entrypoint: &str) -> Option<SavedPreview> {
    let saved = app.state::<Store>().preview(path, entrypoint).ok()??;
    serde_json::from_str(&saved).ok()
}

pub fn save(app: &AppHandle, path: &str, entrypoint: &str, document: &PagedDocument) {
    let store = app.state::<Store>();
    if !workspace::workspace_path(app, &store, path).is_ok_and(|full| full.exists()) {
        return;
    }
    let indices: Vec<usize> = (0..document.pages().len().min(MAX_PAGES)).collect();
    let mut drawn = drawing::draw(document, &svg_options(document), &indices);
    drawn.sort_by_key(|(index, _)| *index);
    let pages = within_limit(drawn.into_iter().map(|(_, svg)| svg).collect());
    let preview = SavedPreview { pages, stats: extract_stats(document) };
    if let Ok(content) = serde_json::to_string(&preview) {
        let _ = store.save_preview(path, entrypoint, &content);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pages_past_the_size_limit_are_left_out() {
        let large = "x".repeat(MAX_BYTES / 2);
        assert_eq!(within_limit(vec![large.clone(), large.clone(), large]).len(), 2);
    }
}
