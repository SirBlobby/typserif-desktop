use std::collections::HashMap;
use std::path::PathBuf;

use tauri::AppHandle;

use super::records::{Kind, Record};
use crate::db::Store;
use crate::join_path;
use crate::drive::workspace::workspace_path;

pub const TEAMS_FOLDER: &str = "Teams";
pub const SHARED_FOLDER: &str = "Shared with me";
pub const TRASH_FOLDER: &str = ".typserif-trash";
pub const DRAWING_EXTENSION: &str = ".excalidraw";

const UNSAFE_CHARACTERS: [char; 9] = ['/', '\\', ':', '*', '?', '"', '<', '>', '|'];

pub fn safe_name(name: &str) -> String {
    let cleaned = name.replace(UNSAFE_CHARACTERS, "-");
    let cleaned = cleaned.trim().trim_matches('.');
    if cleaned.is_empty() { "Untitled".to_string() } else { cleaned.to_string() }
}

pub fn parent_of(path: &str) -> String {
    path.rsplit_once('/').map(|(parent, _)| parent.to_string()).unwrap_or_default()
}

pub fn file_name(path: &str) -> String {
    path.rsplit('/').next().unwrap_or(path).to_string()
}

pub fn item_name(kind: Kind, path: &str) -> String {
    let name = file_name(path);
    match kind {
        Kind::Document | Kind::Drawing => name.rsplit_once('.').map(|(stem, _)| stem.to_string()).filter(|stem| !stem.is_empty()).unwrap_or(name),
        Kind::Folder | Kind::Project => name,
    }
}

pub fn local_name(kind: Kind, cloud_name: &str, current_path: Option<&str>) -> String {
    let base = safe_name(cloud_name);
    match kind {
        Kind::Drawing => format!("{base}{DRAWING_EXTENSION}"),
        Kind::Document => {
            let extension = current_path.and_then(|path| file_name(path).rsplit_once('.').map(|(_, extension)| extension.to_string())).unwrap_or_else(|| "typ".to_string());
            format!("{base}.{extension}")
        }
        Kind::Folder | Kind::Project => base,
    }
}

pub struct Layout<'a> {
    pub app: &'a AppHandle,
    pub store: &'a Store,
    pub base: String,
}

impl Layout<'_> {
    pub fn full(&self, path: &str) -> Result<PathBuf, String> {
        workspace_path(self.app, self.store, path)
    }

    pub fn exists(&self, path: &str) -> bool {
        self.full(path).is_ok_and(|full| full.exists())
    }

    pub fn folder_paths(&self, records: &[Record]) -> HashMap<String, String> {
        records.iter().filter(|record| record.kind == Kind::Folder).map(|record| (record.cloud_id.clone(), record.path.clone())).collect()
    }

    pub fn parent_for(&self, folder_paths: &HashMap<String, String>, folder_id: Option<&str>) -> String {
        folder_id.and_then(|id| folder_paths.get(id)).cloned().unwrap_or_else(|| self.base.clone())
    }

    pub fn folder_id_for(&self, folder_paths: &HashMap<String, String>, parent: &str) -> Option<String> {
        if parent == self.base {
            return None;
        }
        folder_paths.iter().find(|(_, path)| path.as_str() == parent).map(|(id, _)| id.clone())
    }

    pub fn free_path(&self, parent: &str, name: &str) -> Result<String, String> {
        let candidate = join_path(parent, name);
        if !self.exists(&candidate) {
            return Ok(candidate);
        }
        let (stem, extension) = match name.rsplit_once('.') {
            Some((stem, extension)) if !stem.is_empty() => (stem.to_string(), format!(".{extension}")),
            _ => (name.to_string(), String::new()),
        };
        (2..1000)
            .map(|index| join_path(parent, &format!("{stem} ({index}){extension}")))
            .find(|path| !self.exists(path))
            .ok_or_else(|| format!("No free name for '{name}'"))
    }

    pub fn move_path(&self, from: &str, to: &str) -> Result<(), String> {
        let destination = self.full(to)?;
        if let Some(parent) = destination.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        std::fs::rename(self.full(from)?, destination).map_err(|e| e.to_string())?;
        self.store.rename_project(from, to)?;
        self.store.move_tracked_paths(from, to)?;
        super::records::shift_synced_paths(self.store, from, to)
    }

    pub fn move_to_trash(&self, root: &str, path: &str) -> Result<(), String> {
        let stamp = chrono::Local::now().format("%Y-%m-%d %H-%M-%S");
        let trash = join_path(root, &join_path(TRASH_FOLDER, &stamp.to_string()));
        let target = {
            let layout = Layout { app: self.app, store: self.store, base: trash.clone() };
            layout.free_path(&trash, &file_name(path))?
        };
        self.move_path(path, &target)?;
        self.store.forget_tracked_paths(&target)
    }

    pub fn is_empty_folder(&self, path: &str) -> bool {
        self.full(path)
            .ok()
            .and_then(|full| std::fs::read_dir(full).ok())
            .is_some_and(|mut entries| entries.all(|entry| entry.is_ok_and(|entry| entry.file_name().to_string_lossy().starts_with('.'))))
    }

    pub fn modified(&self, path: &str) -> Option<i64> {
        let modified = std::fs::metadata(self.full(path).ok()?).ok()?.modified().ok()?;
        modified.duration_since(std::time::UNIX_EPOCH).ok().map(|duration| duration.as_millis() as i64)
    }
}
