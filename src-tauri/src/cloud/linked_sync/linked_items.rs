use std::path::{Path, PathBuf};

use notify::RecursiveMode;
use tauri::AppHandle;

use crate::db::Store;
use crate::drive::workspace::{collect_files, content_hash, relative_path, workspace_path};
use crate::cloud::socket::DeviceEvent;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ItemKind {
    Project,
    Document,
}

#[derive(Clone)]
pub struct LinkedItem {
    pub path: String,
    pub cloud_id: String,
    pub kind: ItemKind,
    pub location: PathBuf,
}

impl LinkedItem {
    pub fn watched_folder(&self) -> Option<(PathBuf, RecursiveMode)> {
        match self.kind {
            ItemKind::Project => Some((self.location.clone(), RecursiveMode::Recursive)),
            ItemKind::Document => Some((self.location.parent()?.to_path_buf(), RecursiveMode::NonRecursive)),
        }
    }

    pub fn contains(&self, changed: &Path) -> bool {
        if self.kind == ItemKind::Document {
            return changed == self.location;
        }
        relative_path(&self.location, changed)
            .is_some_and(|relative| !relative.is_empty() && !relative.starts_with('.'))
    }

    pub fn matches(&self, event: &DeviceEvent) -> bool {
        let changed_id = match self.kind {
            ItemKind::Project => &event.project_id,
            ItemKind::Document => &event.document_id,
        };
        changed_id.as_deref() == Some(self.cloud_id.as_str())
    }

    pub fn has_local_changes(&self, store: &Store) -> Result<bool, String> {
        if self.kind == ItemKind::Document {
            let Some(link) = store.document_link(&self.path)? else {
                return Ok(false);
            };
            let content = std::fs::read(&self.location).map_err(|e| e.to_string())?;
            return Ok(content_hash(&content) != link.base_hash);
        }

        let meta = store.meta(&self.path)?;
        for file in collect_files(&self.location)? {
            let content = std::fs::read(self.location.join(&file)).map_err(|e| e.to_string())?;
            if meta.base_hashes.get(&file) != Some(&content_hash(&content)) {
                return Ok(true);
            }
        }
        Ok(false)
    }
}

fn available_location(app: &AppHandle, store: &Store, path: &str) -> Option<PathBuf> {
    std::fs::canonicalize(workspace_path(app, store, path).ok()?).ok()
}

pub fn linked_items(app: &AppHandle, store: &Store) -> Result<Vec<LinkedItem>, String> {
    let mut items = Vec::new();

    for (path, cloud_id, _) in store.all_cloud_project_links()? {
        if let Some(location) = available_location(app, store, &path).filter(|location| location.is_dir()) {
            items.push(LinkedItem { path, cloud_id, kind: ItemKind::Project, location });
        }
    }
    for (path, cloud_id, _) in store.all_document_links()? {
        if let Some(location) = available_location(app, store, &path).filter(|location| location.is_file()) {
            items.push(LinkedItem { path, cloud_id, kind: ItemKind::Document, location });
        }
    }

    Ok(items)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(kind: ItemKind, location: &str) -> LinkedItem {
        LinkedItem { path: "item".to_string(), cloud_id: "cloud".to_string(), kind, location: PathBuf::from(location) }
    }

    #[test]
    fn projects_contain_their_visible_files() {
        let project = item(ItemKind::Project, "/work/thesis");
        assert!(project.contains(Path::new("/work/thesis/chapters/one.typ")));
        assert!(!project.contains(Path::new("/work/thesis/.git/index")));
        assert!(!project.contains(Path::new("/work/other/main.typ")));
    }

    #[test]
    fn documents_contain_only_themselves() {
        let document = item(ItemKind::Document, "/work/notes.typ");
        assert!(document.contains(Path::new("/work/notes.typ")));
        assert!(!document.contains(Path::new("/work/notes.typ.swp")));
    }
}
