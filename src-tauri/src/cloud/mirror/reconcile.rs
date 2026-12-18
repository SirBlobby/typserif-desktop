use super::layout::{item_name, local_name, parent_of, safe_name};
use super::records::{Kind, Record};
use super::space::SpaceSync;
use crate::join_path;

fn depth(path: &str) -> usize {
    path.matches('/').count()
}

impl SpaceSync<'_> {
    pub fn reconcile(&mut self) {
        self.forget_outside_root();
        self.reconcile_folder_moves();
        self.reconcile_items();
        self.reconcile_folder_deletions();
    }

    fn forget_outside_root(&mut self) {
        let inside = format!("{}/", self.root);
        let stale: Vec<Record> = self.records.iter().filter(|record| !record.path.starts_with(&inside)).cloned().collect();
        for record in stale {
            self.forget(&record);
        }
    }

    fn can_change_cloud(&self) -> bool {
        self.writable && !self.shared && self.features.renames
    }

    fn reconcile_folder_moves(&mut self) {
        let mut folders: Vec<Record> = self.records.iter().filter(|record| record.kind == Kind::Folder).cloned().collect();
        folders.sort_by_key(|record| depth(&record.synced_path));
        for stale in folders {
            let Some(mut record) = self.records.iter().find(|current| current.kind == Kind::Folder && current.cloud_id == stale.cloud_id).cloned() else { continue };
            let Some(cloud) = self.snapshot.folder(&record.cloud_id).cloned() else { continue };
            if !self.layout.exists(&record.path) {
                continue;
            }
            let local_moved = record.path != record.synced_path;
            let cloud_moved = cloud.name != record.name || cloud.parent_id != record.folder_id;
            if local_moved && self.can_change_cloud() {
                let parent_id = match self.ensure_cloud_folder(&parent_of(&record.path)) {
                    Ok(parent_id) => parent_id,
                    Err(error) => {
                        self.problem(&record.path, error);
                        continue;
                    }
                };
                let name = item_name(Kind::Folder, &record.path);
                match self.cloud.relocate(Kind::Folder, &record.cloud_id, parent_id.as_deref(), &name) {
                    Ok(()) => {
                        record.name = name;
                        record.folder_id = parent_id;
                        self.report.renamed += 1;
                    }
                    Err(error) => self.problem(&record.path, error),
                }
            } else if cloud_moved {
                let folder_paths = self.layout.folder_paths(&self.records);
                let parent = self.layout.parent_for(&folder_paths, cloud.parent_id.as_deref());
                let wanted = join_path(&parent, &safe_name(&cloud.name));
                if wanted != record.path {
                    let moved = self.layout.free_path(&parent, &safe_name(&cloud.name)).and_then(|target| {
                        self.layout.move_path(&record.path, &target)?;
                        Ok(target)
                    });
                    match moved {
                        Ok(target) => {
                            record.path = target;
                            self.report.renamed += 1;
                        }
                        Err(error) => self.problem(&record.path, error),
                    }
                }
                record.name = cloud.name.clone();
                record.folder_id = cloud.parent_id.clone();
            }
            record.synced_path = record.path.clone();
            self.remember(record);
            self.reload_records();
        }
    }

    fn reconcile_items(&mut self) {
        let items: Vec<Record> = self.records.iter().filter(|record| record.kind != Kind::Folder).cloned().collect();
        for mut record in items {
            let cloud = self.snapshot.find(record.kind, &record.cloud_id).cloned();
            let here = self.layout.exists(&record.path);
            match (cloud, here) {
                (None, true) => match self.layout.move_to_trash(&self.root, &record.path) {
                    Ok(()) => {
                        self.report.trashed_here += 1;
                        self.forget(&record);
                    }
                    Err(error) => self.problem(&record.path, error),
                },
                (None, false) => self.forget(&record),
                (Some(_), false) => {
                    if self.shared {
                        continue;
                    }
                    if self.writable {
                        match self.cloud.delete(record.kind, &record.cloud_id) {
                            Ok(()) => self.report.trashed_in_cloud += 1,
                            Err(error) => {
                                self.problem(&record.path, error);
                                continue;
                            }
                        }
                    }
                    self.forget(&record);
                }
                (Some(cloud), true) => {
                    let local_moved = record.path != record.synced_path;
                    let cloud_moved = cloud.name != record.name || cloud.folder_id != record.folder_id || (!local_moved && self.misplaced(&record, cloud.folder_id.as_deref()));
                    let mut name = cloud.name.clone();
                    let mut folder_id = cloud.folder_id.clone();
                    if local_moved && self.can_change_cloud() {
                        match self.push_location(&record) {
                            Ok((pushed_name, pushed_folder)) => {
                                name = pushed_name;
                                folder_id = pushed_folder;
                                self.report.renamed += 1;
                            }
                            Err(error) => self.problem(&record.path, error),
                        }
                    } else if cloud_moved {
                        if let Err(error) = self.follow_cloud_location(&mut record, &cloud.name, cloud.folder_id.as_deref()) {
                            self.problem(&record.path, error);
                        }
                    }
                    if record.kind == Kind::Drawing && self.features.drawings {
                        self.sync_drawing(&mut record, &cloud.updated_at);
                    }
                    record.synced_path = record.path.clone();
                    record.name = name;
                    record.folder_id = folder_id;
                    self.remember(record);
                }
            }
        }
    }

    fn misplaced(&self, record: &Record, folder_id: Option<&str>) -> bool {
        if self.shared {
            return false;
        }
        let folder_paths = self.layout.folder_paths(&self.records);
        if folder_id.is_some_and(|id| !folder_paths.contains_key(id)) {
            return false;
        }
        parent_of(&record.path) != self.layout.parent_for(&folder_paths, folder_id)
    }

    fn push_location(&mut self, record: &Record) -> Result<(String, Option<String>), String> {
        let folder_id = if self.shared { None } else { self.ensure_cloud_folder(&parent_of(&record.path))? };
        let name = item_name(record.kind, &record.path);
        self.cloud.relocate(record.kind, &record.cloud_id, folder_id.as_deref(), &name)?;
        Ok((name, folder_id))
    }

    fn follow_cloud_location(&mut self, record: &mut Record, cloud_name: &str, folder_id: Option<&str>) -> Result<(), String> {
        let folder_paths = self.layout.folder_paths(&self.records);
        let parent = if self.shared { self.layout.base.clone() } else { self.layout.parent_for(&folder_paths, folder_id) };
        let name = local_name(record.kind, cloud_name, Some(&record.path));
        if join_path(&parent, &name) == record.path {
            return Ok(());
        }
        let target = self.layout.free_path(&parent, &name)?;
        self.layout.move_path(&record.path, &target)?;
        record.path = target;
        self.report.renamed += 1;
        Ok(())
    }

    fn sync_drawing(&mut self, record: &mut Record, cloud_updated_at: &str) {
        let local_modified = self.layout.modified(&record.path);
        let local_changed = record.local_modified.is_some() && local_modified != record.local_modified;
        let cloud_changed = record.cloud_updated_at.as_deref().is_some_and(|known| known != cloud_updated_at);
        let result = if cloud_changed {
            self.pull_drawing(record, local_changed)
        } else if local_changed && self.writable {
            self.layout
                .full(&record.path)
                .and_then(|full| std::fs::read_to_string(full).map_err(|e| e.to_string()))
                .and_then(|scene| self.cloud.put_drawing_scene(&record.cloud_id, scene))
        } else {
            Ok(())
        };
        if let Err(error) = result {
            self.problem(&record.path, error);
        }
        record.cloud_updated_at = Some(cloud_updated_at.to_string());
        record.local_modified = self.layout.modified(&record.path);
    }

    fn pull_drawing(&mut self, record: &Record, keep_local_copy: bool) -> Result<(), String> {
        let scene = self.cloud.drawing_file(&record.cloud_id)?;
        let full = self.layout.full(&record.path)?;
        if keep_local_copy {
            let name = format!("{} (conflict).excalidraw", item_name(Kind::Drawing, &record.path));
            let copy = self.layout.free_path(&parent_of(&record.path), &name)?;
            std::fs::copy(&full, self.layout.full(&copy)?).map_err(|e| e.to_string())?;
        }
        std::fs::write(full, scene).map_err(|e| e.to_string())
    }

    fn reconcile_folder_deletions(&mut self) {
        let mut folders: Vec<Record> = self.records.iter().filter(|record| record.kind == Kind::Folder).cloned().collect();
        folders.sort_by_key(|record| std::cmp::Reverse(depth(&record.path)));
        for record in folders {
            let in_cloud = self.snapshot.folder(&record.cloud_id).is_some();
            let here = self.layout.exists(&record.path);
            if in_cloud && here {
                continue;
            }
            if here {
                let removed = if self.layout.is_empty_folder(&record.path) {
                    self.layout.full(&record.path).and_then(|full| std::fs::remove_dir_all(full).map_err(|e| e.to_string()))
                } else {
                    self.layout.move_to_trash(&self.root, &record.path)
                };
                if let Err(error) = removed {
                    self.problem(&record.path, error);
                    continue;
                }
            } else if in_cloud && self.writable {
                if let Err(error) = self.cloud.delete(Kind::Folder, &record.cloud_id) {
                    self.problem(&record.path, error);
                    continue;
                }
                self.report.trashed_in_cloud += 1;
            }
            self.forget(&record);
        }
    }
}
