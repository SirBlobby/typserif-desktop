use std::path::Path;

use tauri::AppHandle;

use super::records;
use crate::db::Store;
use crate::drive::workspace::workspace_path;

fn is_inside(path: &str, folder: &str) -> bool {
    path == folder || path.starts_with(&format!("{folder}/"))
}

fn holds_no_files(folder: &Path) -> bool {
    let Ok(entries) = std::fs::read_dir(folder) else { return false };
    entries.filter_map(|entry| entry.ok()).all(|entry| {
        let path = entry.path();
        path.is_dir() && holds_no_files(&path)
    })
}

fn clear_target(target: &Path, name: &str) -> Result<(), String> {
    if !target.exists() {
        return Ok(());
    }
    if !target.is_dir() || !holds_no_files(target) {
        return Err(format!("'{name}' already has files in it. Choose a new or empty folder"));
    }
    std::fs::remove_dir_all(target).map_err(|e| e.to_string())
}

pub fn move_sync_folder(app: &AppHandle, store: &Store, from: &str, to: &str) -> Result<(), String> {
    if is_inside(to, from) || is_inside(from, to) {
        return Err("The new sync folder cannot be inside the old one, or the old one inside it".to_string());
    }
    let old_folder = workspace_path(app, store, from)?;
    let new_folder = workspace_path(app, store, to)?;
    if !old_folder.is_dir() {
        return records::forget_all(store);
    }
    clear_target(&new_folder, to)?;
    if let Some(parent) = new_folder.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    std::fs::rename(&old_folder, &new_folder).map_err(|e| e.to_string())?;
    store.move_tracked_paths(from, to)?;
    store.move_folder_colors(from, to)?;
    store.move_previews(from, to)?;
    records::shift_synced_paths(store, from, to)
}
