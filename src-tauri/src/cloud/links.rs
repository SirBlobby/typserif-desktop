use serde::Serialize;
use tauri::{AppHandle, State};

use crate::db::Store;
use crate::cloud::sync::{ProjectSummary, SyncReport};
use crate::drive::workspace::workspace_path;
use crate::{cloud::credentials as cloud_credentials, db, join_path, compile::latex, drive::workspace::load_project, cloud::requests as review, cloud::sync, drive::workspace};
use crate::drive::entries::is_latex_language;

pub fn document_file_name(title: &str, language: &str) -> String {
    let mut name = title.replace('/', "-").trim().to_string();
    if name.is_empty() {
        name = "document".to_string();
    }
    let extension = if language == "latex" { ".tex" } else { ".typ" };
    if !name.to_lowercase().ends_with(extension) {
        name.push_str(extension);
    }
    name
}

pub fn write_linked_document(app: &AppHandle, store: &Store, path: &str, document: &sync::DocumentContent) -> Result<(), String> {
    let full = workspace_path(app, store, path)?;
    if let Some(dir) = full.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    std::fs::write(&full, &document.content).map_err(|e| e.to_string())?;
    store.save_document_link(path, &document.id, &document.hash, &document.role, &document.content)
}

#[tauri::command(async)]
pub fn cloud_download_document(
    app: AppHandle,
    store: State<'_, Store>,
    document_id: String,
    parent: String,
) -> Result<String, String> {
    let (server_url, token) = cloud_credentials(&app, &store)?;

    sync::report_progress(&app, "document", 0, 1, false);
    let document = sync::pull_document(&server_url, &token, &document_id)?;
    sync::report_progress(&app, &document.title, 1, 1, true);

    let path = join_path(&parent, &document_file_name(&document.title, &document.language));
    write_linked_document(&app, &store, &path, &document)?;
    Ok(path)
}

#[tauri::command(async)]
pub fn cloud_room_id(
    app: AppHandle,
    store: State<'_, Store>,
    path: String,
    file: String,
) -> Result<Option<String>, String> {
    if let Some(link) = store.document_link(&path)? {
        return Ok(Some(link.document_id));
    }

    let meta = store.meta(&path)?;
    let Some(cloud_project_id) = meta.cloud_project_id else {
        return Ok(None);
    };

    let (server_url, token) = cloud_credentials(&app, &store)?;
    let manifest = sync::get_manifest(&server_url, &token, &cloud_project_id)?;

    Ok(manifest
        .files
        .into_iter()
        .find(|entry| entry.path == file)
        .map(|entry| format!("project:{}:{}", cloud_project_id, entry.id)))
}

#[tauri::command(async)]
pub fn cloud_review_request(
    app: AppHandle,
    store: State<'_, Store>,
    method: String,
    path: String,
    body: Option<serde_json::Value>,
) -> Result<serde_json::Value, String> {
    let (server_url, token) = cloud_credentials(&app, &store)?;
    review::request(&server_url, &token, &method, &path, body)
}

#[tauri::command(async)]
pub fn cloud_download_font(app: AppHandle, store: State<'_, Store>, file_id: String, file_name: String) -> Result<(), String> {
    let (server_url, token) = cloud_credentials(&app, &store)?;
    let data = review::font_file(&server_url, &token, &file_id)?;
    crate::fonts::user::add_font_bytes(&file_name, data)
}

#[tauri::command(async)]
pub fn cloud_user_avatar(app: AppHandle, store: State<'_, Store>, user_id: String) -> Result<Option<String>, String> {
    let (server_url, token) = cloud_credentials(&app, &store)?;
    review::user_avatar(&server_url, &token, &user_id)
}

#[tauri::command(async)]
pub fn cloud_unlink_document(store: State<'_, Store>, path: String) -> Result<(), String> {
    store.forget_document_link(&path)
}

#[tauri::command(async)]
pub fn cloud_create_document(
    app: AppHandle,
    store: State<'_, Store>,
    path: String,
    title: String,
) -> Result<String, String> {
    let (server_url, token) = cloud_credentials(&app, &store)?;
    let full = workspace_path(&app, &store, &path)?;
    let content = std::fs::read_to_string(&full).map_err(|e| e.to_string())?;

    let language = if latex::is_latex_file(&path) { "latex" } else { "typst" };
    let document = sync::create_document(&server_url, &token, title.trim(), &content, None, language)?;

    store.save_document_link(
        &path,
        &document.id,
        &document.hash,
        &document.role,
        &document.content,
    )?;

    Ok(document.id)
}

#[derive(Serialize)]
pub struct LinkedDocument {
    pub path: String,
    pub document_id: String,
    pub synced_at: Option<String>,
    pub sync_state: Option<String>,
}

#[tauri::command(async)]
pub fn cloud_linked_documents(
    app: AppHandle,
    store: State<'_, Store>,
) -> Result<Vec<LinkedDocument>, String> {
    let mut linked = Vec::new();

    for (path, document_id, synced_at) in store.all_document_links()? {
        let Ok(full) = workspace_path(&app, &store, &path) else {
            continue;
        };
        if !full.is_file() {
            continue;
        }

        linked.push(LinkedDocument {
            sync_state: workspace::sync_state_of(&full, synced_at.as_deref()),
            path,
            document_id,
            synced_at,
        });
    }

    Ok(linked)
}

#[derive(Serialize)]
pub struct LinkedProject {
    pub path: String,
    pub cloud_project_id: String,
    pub synced_at: Option<String>,
    pub sync_state: Option<String>,
}

#[tauri::command(async)]
pub fn cloud_linked_projects(
    app: AppHandle,
    store: State<'_, Store>,
) -> Result<Vec<LinkedProject>, String> {
    let mut linked = Vec::new();

    for (path, cloud_project_id, synced_at) in store.all_cloud_project_links()? {
        let Ok(full) = workspace_path(&app, &store, &path) else {
            continue;
        };
        if !full.is_dir() {
            continue;
        }

        linked.push(LinkedProject {
            sync_state: workspace::project_sync_state(&full, synced_at.as_deref()),
            path,
            cloud_project_id,
            synced_at,
        });
    }

    Ok(linked)
}

#[tauri::command(async)]
pub fn cloud_document_link(
    store: State<'_, Store>,
    path: String,
) -> Result<Option<db::DocumentLink>, String> {
    store.document_link(&path)
}

#[tauri::command(async)]
pub fn cloud_create_project(
    app: AppHandle,
    store: State<'_, Store>,
    name: String,
    folder_id: Option<String>,
    language: Option<String>,
) -> Result<ProjectSummary, String> {
    let (server_url, token) = cloud_credentials(&app, &store)?;
    let entrypoint = if is_latex_language(&language) { "main.tex" } else { "main.typ" };
    sync::create_cloud_project(&server_url, &token, name.trim(), folder_id.as_deref(), Some(entrypoint))
}

#[tauri::command(async)]
pub fn cloud_new_document(
    app: AppHandle,
    store: State<'_, Store>,
    title: String,
    folder_id: Option<String>,
    language: Option<String>,
) -> Result<sync::DocumentContent, String> {
    let title = title.trim();
    if title.is_empty() {
        return Err("Document name cannot be empty".to_string());
    }

    let (server_url, token) = cloud_credentials(&app, &store)?;
    let (content, language_name) = if is_latex_language(&language) {
        (latex::LATEX_STARTER.replace("New Document", title), "latex")
    } else {
        (format!("= {}\n\nStart writing here.\n", title), "typst")
    };
    sync::create_document(&server_url, &token, title, &content, folder_id.as_deref(), language_name)
}

#[tauri::command(async)]
pub fn cloud_new_drawing(app: AppHandle, store: State<'_, Store>, title: String, folder_id: Option<String>) -> Result<sync::DocumentContent, String> {
    let title = title.trim();
    if title.is_empty() {
        return Err("Drawing name cannot be empty".to_string());
    }
    let (server_url, token) = cloud_credentials(&app, &store)?;
    sync::create_document(&server_url, &token, title, "", folder_id.as_deref(), "drawing")
}

#[tauri::command(async)]
pub fn cloud_delete_project(app: AppHandle, store: State<'_, Store>, cloud_project_id: String) -> Result<(), String> {
    let (server_url, token) = cloud_credentials(&app, &store)?;
    sync::delete_cloud_project(&server_url, &token, &cloud_project_id)
}

#[tauri::command(async)]
pub fn cloud_clone_project(
    app: AppHandle,
    store: State<'_, Store>,
    cloud_project_id: String,
    project_name: String,
    parent: String,
) -> Result<SyncReport, String> {
    let (server_url, token) = cloud_credentials(&app, &store)?;
    let project = join_path(&parent, project_name.trim());
    let dir = workspace_path(&app, &store, &project)?;
    if dir.exists() {
        return Err(format!("A project named '{}' already exists", project_name));
    }
    sync::clone_cloud_project(
        &server_url,
        &token,
        &app,
        &store,
        &project,
        &dir,
        &cloud_project_id,
    )
}

#[tauri::command(async)]
pub fn cloud_unlink_project(app: AppHandle, store: State<'_, Store>, project: String) -> Result<(), String> {
    let (dir, mut meta) = load_project(&app, &store, &project)?;
    meta.cloud_project_id = None;
    meta.base_hashes.clear();
    meta.last_synced_at = None;
    let _ = dir;
    store.forget_project(&project)
}
