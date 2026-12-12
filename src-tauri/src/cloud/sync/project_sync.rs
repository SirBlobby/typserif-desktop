use serde::Serialize;
use std::collections::HashSet;
use std::path::Path;

use super::local_files::{Conflict, SyncReport, check_folder_has_files, read_local, write_if_unchanged, write_local};
use super::projects::{PushResult, delete_remote_file, get_manifest, pull_file, push_file};
use crate::db::Store;
use crate::drive::workspace::{collect_files, content_hash, is_text_file, project_file_path, ProjectMeta};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LocalDeletions {
    Send,
    Keep,
}

pub fn pull_project(
    server_url: &str,
    token: &str,
    store: &Store,
    project: &str,
    project_dir: &Path,
    meta: &mut ProjectMeta,
) -> Result<SyncReport, String> {
    let cloud_project_id = meta
        .cloud_project_id
        .clone()
        .ok_or("Project is not linked to a cloud project")?;

    let manifest = get_manifest(server_url, token, &cloud_project_id)?;
    let mut report = SyncReport::default();

    let local_files: HashSet<String> = collect_files(project_dir)?.into_iter().collect();
    check_folder_has_files(local_files.len(), meta)?;
    let mut remote_paths = HashSet::new();

    for entry in &manifest.files {
        remote_paths.insert(entry.path.clone());

        let base = meta.base_hashes.get(&entry.path).cloned();
        let local_exists = local_files.contains(&entry.path);

        if !local_exists {
            if base.as_deref() == Some(entry.hash.as_str()) {
                continue;
            }
            let remote = pull_file(server_url, token, &cloud_project_id, &entry.path)?;
            let full = project_file_path(project_dir, &entry.path)?;
            if !write_if_unchanged(&full, None, &remote.bytes()?)? {
                continue;
            }
            meta.base_hashes.insert(entry.path.clone(), remote.hash);
            report.pulled.push(entry.path.clone());
            continue;
        }

        let local_bytes = read_local(project_dir, &entry.path)?;
        let local_hash = content_hash(&local_bytes);

        if local_hash == entry.hash {
            meta.base_hashes.insert(entry.path.clone(), entry.hash.clone());
            continue;
        }

        if base.as_deref() == Some(entry.hash.as_str()) {
            continue;
        }

        let remote = pull_file(server_url, token, &cloud_project_id, &entry.path)?;
        let remote_bytes = remote.bytes()?;

        if base.as_deref() == Some(local_hash.as_str()) {
            let full = project_file_path(project_dir, &entry.path)?;
            if !write_if_unchanged(&full, Some(&local_bytes), &remote_bytes)? {
                continue;
            }
            meta.base_hashes.insert(entry.path.clone(), remote.hash);
            report.pulled.push(entry.path.clone());
            continue;
        }

        if !is_text_file(&entry.path) || remote.kind == "binary" {
            report.conflicts.push(Conflict {
                path: entry.path.clone(),
                local_text: String::new(),
                remote_text: String::new(),
                merged_text: String::new(),
                server_hash: remote.hash,
                auto_merged: false,
                binary: true,
            });
            continue;
        }

        let local_text = String::from_utf8_lossy(&local_bytes).to_string();
        let remote_text = String::from_utf8_lossy(&remote_bytes).to_string();
        let base_text = read_base_snapshot(store, project, &entry.path);

        match diffy::merge(&base_text, &local_text, &remote_text) {
            Ok(merged) => {
                let full = project_file_path(project_dir, &entry.path)?;
                if !write_if_unchanged(&full, Some(&local_bytes), merged.as_bytes())? {
                    continue;
                }
                store.save_base_snapshot(project, &entry.path, &remote.hash, &remote_bytes)?;
                meta.base_hashes.insert(entry.path.clone(), remote.hash);
                report.merged.push(entry.path.clone());
            }
            Err(conflicted) => {
                report.conflicts.push(Conflict {
                    path: entry.path.clone(),
                    local_text,
                    remote_text,
                    merged_text: conflicted,
                    server_hash: remote.hash,
                    auto_merged: false,
                    binary: false,
                });
            }
        }
    }

    let vanished: Vec<String> = meta
        .base_hashes
        .keys()
        .filter(|path| !remote_paths.contains(*path) && local_files.contains(*path))
        .cloned()
        .collect();

    for path in vanished {
        let local_bytes = read_local(project_dir, &path)?;
        let base = meta.base_hashes.get(&path).cloned().unwrap_or_default();
        if content_hash(&local_bytes) == base {
            let full = project_file_path(project_dir, &path)?;
            let _ = std::fs::remove_file(full);
            meta.base_hashes.remove(&path);
            report.deleted_local.push(path);
        }
    }

    meta.entrypoint = manifest.entrypoint;
    meta.last_synced_at = Some(chrono::Utc::now().to_rfc3339());
    store.save_meta(project, meta)?;
    save_base_snapshots(store, project, project_dir, meta)?;

    Ok(report)
}

pub fn push_project(
    server_url: &str,
    token: &str,
    store: &Store,
    project: &str,
    project_dir: &Path,
    meta: &mut ProjectMeta,
    local_deletions: LocalDeletions,
) -> Result<SyncReport, String> {
    let cloud_project_id = meta
        .cloud_project_id
        .clone()
        .ok_or("Project is not linked to a cloud project")?;

    let mut report = SyncReport::default();
    let local_files = collect_files(project_dir)?;
    check_folder_has_files(local_files.len(), meta)?;
    let local_set: HashSet<String> = local_files.iter().cloned().collect();

    for path in &local_files {
        let bytes = read_local(project_dir, path)?;
        let hash = content_hash(&bytes);
        let base = meta.base_hashes.get(path).cloned();

        if base.as_deref() == Some(hash.as_str()) {
            continue;
        }

        match push_file(
            server_url,
            token,
            &cloud_project_id,
            path,
            &bytes,
            base.as_deref(),
        )? {
            PushResult::Applied => {
                meta.base_hashes.insert(path.clone(), hash);
                report.pushed.push(path.clone());
            }
            PushResult::Conflict {
                server_hash,
                server_text,
            } => {
                let binary = !is_text_file(path);
                report.conflicts.push(Conflict {
                    path: path.clone(),
                    local_text: if binary {
                        String::new()
                    } else {
                        String::from_utf8_lossy(&bytes).to_string()
                    },
                    remote_text: server_text.clone(),
                    merged_text: server_text,
                    server_hash,
                    auto_merged: false,
                    binary,
                });
            }
        }
    }

    let removed: Vec<String> = meta
        .base_hashes
        .keys()
        .filter(|path| local_deletions == LocalDeletions::Send && !local_set.contains(*path))
        .cloned()
        .collect();

    for path in removed {
        delete_remote_file(server_url, token, &cloud_project_id, &path)?;
        meta.base_hashes.remove(&path);
        report.deleted_remote.push(path);
    }

    meta.last_synced_at = Some(chrono::Utc::now().to_rfc3339());
    store.save_meta(project, meta)?;
    save_base_snapshots(store, project, project_dir, meta)?;

    Ok(report)
}

#[derive(Serialize, Clone)]
pub struct DownloadProgress {
    pub label: String,
    pub current: usize,
    pub total: usize,
    pub done: bool,
}

pub const PROGRESS_EVENT: &str = "download://progress";

pub fn report_progress(
    app: &tauri::AppHandle,
    label: &str,
    current: usize,
    total: usize,
    done: bool,
) {
    use tauri::Emitter;
    let _ = app.emit(
        PROGRESS_EVENT,
        DownloadProgress {
            label: label.to_string(),
            current,
            total,
            done,
        },
    );
}

pub fn clone_cloud_project(
    server_url: &str,
    token: &str,
    app: &tauri::AppHandle,
    store: &Store,
    project: &str,
    project_dir: &Path,
    cloud_project_id: &str,
) -> Result<SyncReport, String> {
    std::fs::create_dir_all(project_dir).map_err(|e| e.to_string())?;

    let manifest = get_manifest(server_url, token, cloud_project_id)?;
    let mut meta = store.meta(project)?;
    meta.cloud_project_id = Some(cloud_project_id.to_string());
    meta.entrypoint = manifest.entrypoint.clone();

    let mut report = SyncReport::default();
    let total = manifest.files.len();

    for (index, entry) in manifest.files.iter().enumerate() {
        report_progress(app, project, index, total, false);

        let remote = pull_file(server_url, token, cloud_project_id, &entry.path)?;
        write_local(project_dir, &entry.path, &remote.bytes()?)?;
        meta.base_hashes.insert(entry.path.clone(), remote.hash);
        report.pulled.push(entry.path.clone());
    }

    report_progress(app, project, total, total, true);
    crate::drive::workspace::ensure_project_marker(project_dir)?;

    meta.last_synced_at = Some(chrono::Utc::now().to_rfc3339());
    store.save_meta(project, &meta)?;
    save_base_snapshots(store, project, project_dir, &meta)?;

    Ok(report)
}

pub fn save_base_snapshots(
    store: &Store,
    project: &str,
    project_dir: &Path,
    meta: &ProjectMeta,
) -> Result<(), String> {
    for (path, base) in &meta.base_hashes {
        let full = project_file_path(project_dir, path)?;
        let Ok(bytes) = std::fs::read(&full) else {
            continue;
        };
        if content_hash(&bytes) == *base {
            store.save_base_snapshot(project, path, base, &bytes)?;
        }
    }

    Ok(())
}

fn read_base_snapshot(store: &Store, project: &str, relative: &str) -> String {
    store
        .base_snapshot(project, relative)
        .ok()
        .flatten()
        .map(|bytes| String::from_utf8_lossy(&bytes).to_string())
        .unwrap_or_default()
}

pub fn resolve_conflict(
    store: &Store,
    project: &str,
    project_dir: &Path,
    meta: &mut ProjectMeta,
    path: &str,
    content: &str,
    server_hash: &str,
) -> Result<(), String> {
    write_local(project_dir, path, content.as_bytes())?;
    meta.base_hashes
        .insert(path.to_string(), server_hash.to_string());
    store.save_meta(project, meta)
}
