use std::collections::{HashMap, HashSet};

use super::cloud::CloudItem;
use super::layout::{item_name, parent_of, safe_name, DRAWING_EXTENSION, SHARED_FOLDER, TEAMS_FOLDER, TRASH_FOLDER};
use super::records::{Kind, Record};
use super::space::SpaceSync;
use crate::cloud::links::{document_file_name, write_linked_document};
use crate::join_path;
use crate::compile::latex;
use crate::cloud::sync::{self, LocalDeletions};
use crate::drive::workspace::{is_document_file, is_project_dir};

const RESERVED_AT_ROOT: [&str; 3] = [TEAMS_FOLDER, SHARED_FOLDER, TRASH_FOLDER];

impl SpaceSync<'_> {
    pub fn discover(&mut self) {
        let linked = self.linked_paths();
        self.adopt_linked(&linked);
        if !self.shared {
            self.download_folders();
        }
        self.download_items(&linked);
        if self.writable && !self.shared {
            let base = self.layout.base.clone();
            self.upload_folder(&base, None);
        }
    }

    fn linked_paths(&self) -> HashMap<String, String> {
        let store = self.layout.store;
        let documents = store.all_document_links().unwrap_or_default().into_iter().map(|(path, id, _)| (id, path));
        let projects = store.all_cloud_project_links().unwrap_or_default().into_iter().map(|(path, id, _)| (id, path));
        documents.chain(projects).collect()
    }

    fn inside_base(&self, path: &str) -> bool {
        path.starts_with(&format!("{}/", self.layout.base))
    }

    fn has_record(&self, kind: Kind, id: &str) -> bool {
        self.records.iter().any(|record| record.kind == kind && record.cloud_id == id)
    }

    fn adopt_linked(&mut self, linked: &HashMap<String, String>) {
        let items: Vec<CloudItem> = self.snapshot.items.iter().filter(|item| item.kind != Kind::Drawing).cloned().collect();
        for item in items {
            if self.has_record(item.kind, &item.id) {
                continue;
            }
            if let Some(path) = linked.get(&item.id).filter(|path| self.inside_base(path)) {
                self.remember(Record::new(item.kind, &item.id, path, &item.name, item.folder_id.as_deref()));
            }
        }
    }

    fn download_folders(&mut self) {
        loop {
            let folder_paths = self.layout.folder_paths(&self.records);
            let ready: Vec<_> = self
                .snapshot
                .folders
                .iter()
                .filter(|folder| !folder_paths.contains_key(&folder.id))
                .filter(|folder| folder.parent_id.as_ref().map_or(true, |parent| folder_paths.contains_key(parent)))
                .cloned()
                .collect();
            if ready.is_empty() {
                return;
            }
            for folder in ready {
                let parent = self.layout.parent_for(&folder_paths, folder.parent_id.as_deref());
                let path = join_path(&parent, &safe_name(&folder.name));
                let created = self.layout.full(&path).and_then(|full| std::fs::create_dir_all(full).map_err(|e| e.to_string()));
                if let Err(error) = created {
                    self.problem(&path, error);
                }
                self.remember(Record::new(Kind::Folder, &folder.id, &path, &folder.name, folder.parent_id.as_deref()));
            }
        }
    }

    fn download_items(&mut self, linked: &HashMap<String, String>) {
        let items: Vec<CloudItem> = self.snapshot.items.clone();
        for item in items {
            let linked_here = linked.get(&item.id).is_some_and(|path| self.layout.exists(path));
            if self.has_record(item.kind, &item.id) || linked_here {
                continue;
            }
            if item.kind == Kind::Drawing && !self.features.drawings {
                continue;
            }
            let folder_paths = self.layout.folder_paths(&self.records);
            let parent = if self.shared { self.layout.base.clone() } else { self.layout.parent_for(&folder_paths, item.folder_id.as_deref()) };
            match self.download_item(&item, &parent) {
                Ok(record) => {
                    self.report.downloaded += 1;
                    self.remember(record);
                }
                Err(error) => self.problem(&item.name, error),
            }
        }
    }

    fn download_item(&mut self, item: &CloudItem, parent: &str) -> Result<Record, String> {
        let layout = &self.layout;
        let path = match item.kind {
            Kind::Document => {
                let document = sync::pull_document(self.cloud.server_url, self.cloud.token, &item.id)?;
                let name = document_file_name(&safe_name(&document.title), &document.language);
                let wanted = join_path(parent, &name);
                let same_text = layout.full(&wanted).ok().and_then(|full| std::fs::read_to_string(full).ok()).is_some_and(|text| text == document.content);
                let path = if same_text { wanted } else { layout.free_path(parent, &name)? };
                write_linked_document(layout.app, layout.store, &path, &document)?;
                path
            }
            Kind::Project => {
                let path = layout.free_path(parent, &safe_name(&item.name))?;
                let dir = layout.full(&path)?;
                sync::clone_cloud_project(self.cloud.server_url, self.cloud.token, layout.app, layout.store, &path, &dir, &item.id)?;
                path
            }
            Kind::Drawing => {
                let scene = self.cloud.drawing_file(&item.id)?;
                let path = layout.free_path(parent, &format!("{}{DRAWING_EXTENSION}", safe_name(&item.name)))?;
                let full = layout.full(&path)?;
                if let Some(folder) = full.parent() {
                    std::fs::create_dir_all(folder).map_err(|e| e.to_string())?;
                }
                std::fs::write(&full, scene).map_err(|e| e.to_string())?;
                path
            }
            Kind::Folder => return Err("Folders are made separately".to_string()),
        };
        let mut record = Record::new(item.kind, &item.id, &path, &item.name, item.folder_id.as_deref());
        if item.kind == Kind::Drawing {
            record.cloud_updated_at = Some(item.updated_at.clone());
            record.local_modified = self.layout.modified(&path);
        }
        Ok(record)
    }

    pub fn ensure_cloud_folder(&mut self, local_path: &str) -> Result<Option<String>, String> {
        if local_path == self.layout.base || !self.inside_base(local_path) {
            return Ok(None);
        }
        let folder_paths = self.layout.folder_paths(&self.records);
        if let Some(id) = self.layout.folder_id_for(&folder_paths, local_path) {
            return Ok(Some(id));
        }
        let parent_id = self.ensure_cloud_folder(&parent_of(local_path))?;
        let name = item_name(Kind::Folder, local_path);
        let existing = self.snapshot.folders.iter().find(|folder| folder.parent_id == parent_id && safe_name(&folder.name) == name).cloned();
        let folder = match existing {
            Some(folder) => folder,
            None => {
                let created = sync::create_folder(self.cloud.server_url, self.cloud.token, &name, parent_id.as_deref())?;
                self.report.folders_created += 1;
                self.snapshot.folders.push(created.clone());
                created
            }
        };
        self.remember(Record::new(Kind::Folder, &folder.id, local_path, &folder.name, parent_id.as_deref()));
        Ok(Some(folder.id))
    }

    fn upload_folder(&mut self, relative: &str, folder_id: Option<String>) {
        let Ok(full) = self.layout.full(relative) else { return };
        let Ok(entries) = std::fs::read_dir(&full) else { return };
        let mut entries: Vec<_> = entries.filter_map(|entry| entry.ok()).collect();
        entries.sort_by_key(|entry| entry.file_name());
        let at_base = relative == self.layout.base;
        let skipped: HashSet<&str> = if at_base && self.key == "personal" { RESERVED_AT_ROOT.into_iter().collect() } else { HashSet::new() };
        for entry in entries {
            let name = entry.file_name().to_string_lossy().to_string();
            if name.starts_with('.') || skipped.contains(name.as_str()) {
                continue;
            }
            let path = join_path(relative, &name);
            let entry_path = entry.path();
            if entry_path.is_dir() && !(is_project_dir(&entry_path) || self.layout.store.has_project(&path).unwrap_or(false)) {
                match self.ensure_cloud_folder(&path) {
                    Ok(child_id) => self.upload_folder(&path, child_id),
                    Err(error) => self.problem(&path, error),
                }
                continue;
            }
            if self.is_recorded(&path) || self.layout.store.linked_to_any_account(&path).unwrap_or(true) {
                continue;
            }
            let kind = if entry_path.is_dir() {
                Kind::Project
            } else if is_document_file(&name) {
                Kind::Document
            } else if name.to_lowercase().ends_with(DRAWING_EXTENSION) && self.features.drawings {
                Kind::Drawing
            } else {
                continue;
            };
            match self.upload_item(kind, &path, folder_id.as_deref()) {
                Ok(record) => {
                    self.report.uploaded += 1;
                    self.remember(record);
                }
                Err(error) => self.problem(&path, error),
            }
        }
    }

    fn upload_item(&mut self, kind: Kind, path: &str, folder_id: Option<&str>) -> Result<Record, String> {
        let store = self.layout.store;
        let full = self.layout.full(path)?;
        let name = item_name(kind, path);
        let (server_url, token) = (self.cloud.server_url, self.cloud.token);
        let cloud_id = match kind {
            Kind::Document => {
                let content = std::fs::read_to_string(&full).map_err(|e| e.to_string())?;
                let language = if latex::is_latex_file(path) { "latex" } else { "typst" };
                let document = sync::create_document(server_url, token, &name, &content, folder_id, language)?;
                store.save_document_link(path, &document.id, &document.hash, &document.role, &document.content)?;
                document.id
            }
            Kind::Project => {
                let mut meta = store.meta(path)?;
                let created = sync::create_cloud_project(server_url, token, &name, folder_id, Some(&meta.entrypoint))?;
                meta.cloud_project_id = Some(created.id.clone());
                meta.base_hashes.clear();
                store.save_meta(path, &meta)?;
                sync::push_project(server_url, token, store, path, &full, &mut meta, LocalDeletions::Send)?;
                created.id
            }
            Kind::Drawing => {
                let scene = std::fs::read_to_string(&full).map_err(|e| e.to_string())?;
                let id = self.cloud.create_drawing(&name, folder_id)?;
                self.cloud.put_drawing_scene(&id, scene)?;
                id
            }
            Kind::Folder => return Err("Folders are made separately".to_string()),
        };
        let mut record = Record::new(kind, &cloud_id, path, &name, folder_id);
        if kind == Kind::Drawing {
            record.local_modified = self.layout.modified(path);
        }
        Ok(record)
    }
}
