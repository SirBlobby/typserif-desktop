use serde::Serialize;
use tauri::{AppHandle, Manager, State};

use crate::db::Store;
use crate::cloud::linked_sync::background::BackgroundSync;
use crate::drive::workspace::{Settings, load_settings, save_settings};

#[derive(Serialize)]
pub struct AppInfo {
    pub version: String,
    pub typst_version: String,
    pub authors: String,
    pub license: String,
    pub tauri_version: String,
}

#[tauri::command]
pub fn app_info() -> AppInfo {
    AppInfo {
        version: env!("CARGO_PKG_VERSION").to_string(),
        typst_version: "0.15.1".to_string(),
        authors: "SirBlobby".to_string(),
        license: "Apache-2.0".to_string(),
        tauri_version: tauri::VERSION.to_string(),
    }
}

#[tauri::command]
pub fn get_settings(app: AppHandle, store: State<'_, Store>) -> Result<Settings, String> {
    load_settings(&app, &store)
}

#[tauri::command]
pub fn update_settings(
    app: AppHandle,
    store: State<'_, Store>,
    workspace_root: Option<String>,
    server_url: Option<String>,
    autosave_seconds: Option<u32>,
    sync_seconds: Option<u32>,
    background_sync: Option<bool>,
) -> Result<Settings, String> {
    let mut settings = load_settings(&app, &store)?;
    if let Some(root) = workspace_root {
        if root.trim().is_empty() {
            return Err("Workspace folder cannot be empty".to_string());
        }
        settings.workspace_root = root;
    }
    if let Some(url) = server_url {
        settings.server_url = url.trim_end_matches('/').to_string();
    }
    if let Some(seconds) = autosave_seconds {
        settings.autosave_seconds = seconds;
    }
    if let Some(seconds) = sync_seconds {
        settings.sync_seconds = seconds;
    }
    if let Some(enabled) = background_sync {
        settings.background_sync = enabled;
    }
    save_settings(&store, &settings)?;
    app.state::<BackgroundSync>().set_enabled(&app, settings.background_sync);
    Ok(settings)
}
