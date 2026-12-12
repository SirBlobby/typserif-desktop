use serde::Deserialize;
use tauri::{AppHandle, State};

use super::background::BackgroundSync;
use super::locks::SyncLocks;
use crate::db::Store;
use crate::cloud::sync::{self, LocalDeletions, SyncReport};
use crate::{cloud::credentials as cloud_credentials, drive::workspace::load_project};

#[derive(Deserialize)]
pub struct ResolutionRequest {
    pub path: String,
    pub content: String,
    pub server_hash: String,
}

#[tauri::command]
pub fn cloud_set_open_item(background: State<'_, BackgroundSync>, path: Option<String>) {
    background.set_open_item(path);
}

#[tauri::command(async)]
pub fn cloud_sync_document(app: AppHandle, path: String) -> Result<SyncReport, String> {
    super::sync_document(&app, &path)
}

#[tauri::command(async)]
pub fn cloud_resolve_document(
    app: AppHandle,
    store: State<'_, Store>,
    locks: State<'_, SyncLocks>,
    path: String,
    content: String,
    server_hash: String,
) -> Result<(), String> {
    let (server_url, token) = cloud_credentials(&app, &store)?;
    locks.run(&path, || {
        sync::resolve_document_conflict(&server_url, &token, &app, &store, &path, &content, &server_hash)
    })
}

#[tauri::command(async)]
pub fn cloud_link_project(
    app: AppHandle,
    store: State<'_, Store>,
    locks: State<'_, SyncLocks>,
    project: String,
    cloud_project_id: Option<String>,
) -> Result<SyncReport, String> {
    let (server_url, token) = cloud_credentials(&app, &store)?;
    locks.run(&project, || {
        let (folder, mut meta) = load_project(&app, &store, &project)?;

        let cloud_project_id = match cloud_project_id {
            Some(id) if !id.trim().is_empty() => id,
            _ => sync::create_cloud_project(&server_url, &token, &project, None, Some(&meta.entrypoint))?.id,
        };

        meta.cloud_project_id = Some(cloud_project_id);
        meta.base_hashes.clear();
        store.save_meta(&project, &meta)?;

        sync::push_project(&server_url, &token, &store, &project, &folder, &mut meta, LocalDeletions::Send)
    })
}

#[tauri::command(async)]
pub fn cloud_push(
    app: AppHandle,
    store: State<'_, Store>,
    locks: State<'_, SyncLocks>,
    project: String,
) -> Result<SyncReport, String> {
    let (server_url, token) = cloud_credentials(&app, &store)?;
    locks.run(&project, || {
        let (folder, mut meta) = load_project(&app, &store, &project)?;
        sync::push_project(&server_url, &token, &store, &project, &folder, &mut meta, LocalDeletions::Send)
    })
}

#[tauri::command(async)]
pub fn cloud_pull(
    app: AppHandle,
    store: State<'_, Store>,
    locks: State<'_, SyncLocks>,
    project: String,
) -> Result<SyncReport, String> {
    let (server_url, token) = cloud_credentials(&app, &store)?;
    locks.run(&project, || {
        let (folder, mut meta) = load_project(&app, &store, &project)?;
        sync::pull_project(&server_url, &token, &store, &project, &folder, &mut meta)
    })
}

#[tauri::command(async)]
pub fn cloud_sync(app: AppHandle, project: String) -> Result<SyncReport, String> {
    super::sync_project(&app, &project, LocalDeletions::Send)
}

#[tauri::command(async)]
pub fn cloud_resolve_conflicts(
    app: AppHandle,
    store: State<'_, Store>,
    locks: State<'_, SyncLocks>,
    project: String,
    resolutions: Vec<ResolutionRequest>,
) -> Result<SyncReport, String> {
    let (server_url, token) = cloud_credentials(&app, &store)?;
    locks.run(&project, || {
        let (folder, mut meta) = load_project(&app, &store, &project)?;

        for resolution in &resolutions {
            sync::resolve_conflict(
                &store,
                &project,
                &folder,
                &mut meta,
                &resolution.path,
                &resolution.content,
                &resolution.server_hash,
            )?;
        }

        sync::push_project(&server_url, &token, &store, &project, &folder, &mut meta, LocalDeletions::Send)
    })
}
