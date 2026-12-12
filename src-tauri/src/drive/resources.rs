use serde::Serialize;
use tauri::{AppHandle, State};

use crate::drive::assets::Asset;
use crate::db::Store;
use crate::drive::workspace::{list_files, read_target_files, resolve_target, workspace_path};
use crate::{drive::assets, compile::pandoc, compile::thumbnails, drive::workspace};

#[tauri::command(async)]
pub fn thumbnail(app: AppHandle, store: State<'_, Store>, path: String) -> Result<thumbnails::Thumbnail, String> {
    thumbnails::thumbnail(&app, &store, &path)
}

#[tauri::command(async)]
pub fn read_image(
    app: AppHandle,
    store: State<'_, Store>,
    path: String,
) -> Result<thumbnails::ImageData, String> {
    thumbnails::read_image(&app, &store, &path)
}

#[tauri::command]
pub fn clear_thumbnails(store: State<'_, Store>) -> Result<(), String> {
    store.clear_thumbnails()
}

#[tauri::command(async)]
pub fn get_cloud_cache(store: State<'_, Store>, key: String) -> Result<Option<String>, String> {
    store.cloud_cache(&key)
}

#[tauri::command(async)]
pub fn save_cloud_cache(store: State<'_, Store>, key: String, payload: String) -> Result<(), String> {
    store.save_cloud_cache(&key, &payload)
}

#[tauri::command(async)]
pub fn list_assets(app: AppHandle, store: State<'_, Store>) -> Result<Vec<Asset>, String> {
    assets::list_assets(&app, &store)
}

#[derive(Serialize)]
pub struct Resource {
    pub name: String,
    pub reference: String,
    pub path: String,
    pub scope: String,
    pub kind: String,
    pub size: u64,
    pub font_families: Vec<String>,
}

pub fn resource_kind(name: &str) -> String {
    if assets::is_font(name) {
        "font"
    } else if assets::is_image(name) {
        "image"
    } else {
        "file"
    }
    .to_string()
}

#[tauri::command(async)]
pub fn list_resources(
    app: AppHandle,
    store: State<'_, Store>,
    path: String,
) -> Result<Vec<Resource>, String> {
    let mut resources = Vec::new();

    for asset in assets::list_assets(&app, &store)? {
        resources.push(Resource {
            reference: asset.name.clone(),
            path: format!("{}/{}", assets::ASSETS_DIR, asset.name),
            scope: "shared".to_string(),
            kind: asset.kind,
            size: asset.size,
            font_families: asset.font_families,
            name: asset.name,
        });
    }

    let target = resolve_target(&app, &store, &path)?;
    let prefix = if target.standalone {
        path.rsplit_once('/').map(|(dir, _)| dir).unwrap_or("")
    } else {
        path.as_str()
    };

    for file in list_files(&target.root)? {
        if file.is_dir || workspace::is_document_file(&file.path) {
            continue;
        }

        let full = target.root.join(&file.path);
        let font_families = if assets::is_font(&file.name) {
            std::fs::read(&full)
                .map(|data| assets::families_in(&data))
                .unwrap_or_default()
        } else {
            Vec::new()
        };

        resources.push(Resource {
            name: file.name,
            reference: file.path.clone(),
            path: if prefix.is_empty() {
                file.path.clone()
            } else {
                format!("{}/{}", prefix, file.path)
            },
            scope: "project".to_string(),
            kind: resource_kind(&file.path),
            size: file.size,
            font_families,
        });
    }

    Ok(resources)
}

#[tauri::command(async)]
pub fn list_font_families(app: AppHandle, store: State<'_, Store>, path: Option<String>) -> Result<Vec<String>, String> {
    let files = match path {
        Some(path) if !path.is_empty() => {
            let target = resolve_target(&app, &store, &path)?;
            read_target_files(&app, &store, &target)?
        }
        _ => assets::asset_files(&app, &store),
    };

    Ok(assets::font_families(&files))
}

#[tauri::command(async)]
pub fn import_assets(app: AppHandle, store: State<'_, Store>, sources: Vec<String>) -> Result<Vec<String>, String> {
    let destination = assets::assets_dir(&app, &store)?;
    assets::import_files(&sources, &destination)
}

#[tauri::command]
pub fn delete_asset(app: AppHandle, store: State<'_, Store>, name: String) -> Result<(), String> {
    assets::delete_asset(&app, &store, &name)
}

#[tauri::command(async)]
pub fn import_into_target(
    app: AppHandle,
    store: State<'_, Store>,
    path: String,
    sources: Vec<String>,
) -> Result<Vec<String>, String> {
    let target = resolve_target(&app, &store, &path)?;
    assets::import_paths(&sources, &target.root)
}

#[tauri::command(async)]
pub fn pandoc_version() -> Option<String> {
    pandoc::version()
}

#[tauri::command(async)]
pub fn pandoc_import(
    app: AppHandle,
    store: State<'_, Store>,
    parent: String,
    source: String,
) -> Result<String, String> {
    let folder = workspace_path(&app, &store, &parent)?;
    let name = pandoc::import(&source, &folder)?;
    Ok(if parent.is_empty() {
        name
    } else {
        format!("{}/{}", parent.trim_end_matches('/'), name)
    })
}

#[tauri::command(async)]
pub fn import_into_folder(
    app: AppHandle,
    store: State<'_, Store>,
    parent: String,
    sources: Vec<String>,
) -> Result<Vec<String>, String> {
    let destination = workspace_path(&app, &store, &parent)?;
    assets::import_paths(&sources, &destination)
}
