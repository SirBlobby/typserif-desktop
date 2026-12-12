use serde::Serialize;
use std::path::Path;

use crate::drive::workspace::{project_file_path, ProjectMeta};

#[derive(Serialize, Clone)]
pub struct Conflict {
    pub path: String,
    pub local_text: String,
    pub remote_text: String,
    pub merged_text: String,
    pub server_hash: String,
    pub auto_merged: bool,
    pub binary: bool,
}

#[derive(Serialize, Default)]
pub struct SyncReport {
    pub pushed: Vec<String>,
    pub pulled: Vec<String>,
    pub deleted_local: Vec<String>,
    pub deleted_remote: Vec<String>,
    pub merged: Vec<String>,
    pub conflicts: Vec<Conflict>,
}

pub(super) fn read_local(project_dir: &Path, relative: &str) -> Result<Vec<u8>, String> {
    let full = project_file_path(project_dir, relative)?;
    std::fs::read(&full).map_err(|e| e.to_string())
}

pub(super) fn write_local(project_dir: &Path, relative: &str, bytes: &[u8]) -> Result<(), String> {
    let full = project_file_path(project_dir, relative)?;
    if let Some(parent) = full.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    std::fs::write(&full, bytes).map_err(|e| e.to_string())
}

pub(super) fn write_if_unchanged(full: &Path, expected: Option<&[u8]>, bytes: &[u8]) -> Result<bool, String> {
    let current = std::fs::read(full).ok();
    if current.as_deref() != expected {
        return Ok(false);
    }
    if let Some(parent) = full.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    std::fs::write(full, bytes).map_err(|e| e.to_string())?;
    Ok(true)
}

pub(super) fn check_folder_has_files(local_file_count: usize, meta: &ProjectMeta) -> Result<(), String> {
    if local_file_count == 0 && !meta.base_hashes.is_empty() {
        return Err("The project folder is empty, so nothing was synced. Check that its drive is connected.".to_string());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_empty_folder_stops_the_sync_of_a_synced_project() {
        let mut meta = ProjectMeta::default();
        assert!(check_folder_has_files(0, &meta).is_ok());
        meta.base_hashes.insert("main.typ".to_string(), "hash".to_string());
        assert!(check_folder_has_files(0, &meta).is_err());
        assert!(check_folder_has_files(1, &meta).is_ok());
    }

    #[test]
    fn files_changed_by_another_app_are_not_overwritten() {
        let file = std::env::temp_dir().join(format!("typserif-desktop-sync-test-{}", std::process::id()));
        std::fs::write(&file, "edited elsewhere").unwrap();
        assert!(!write_if_unchanged(&file, Some(b"old"), b"cloud").unwrap());
        assert!(!write_if_unchanged(&file, None, b"cloud").unwrap());
        assert!(write_if_unchanged(&file, Some(b"edited elsewhere"), b"cloud").unwrap());
        assert_eq!(std::fs::read(&file).unwrap(), b"cloud");
        std::fs::remove_file(&file).unwrap();
    }
}
