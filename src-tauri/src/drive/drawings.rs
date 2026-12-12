use std::path::PathBuf;
use tauri::{AppHandle, Manager, State};

use crate::db::Store;
use crate::drive::workspace::workspace_path;

pub const DRAWING_EXTENSION: &str = ".excalidraw";
const LIBRARY_FILE: &str = "drawing-library.json";
const MAX_SCENE_BYTES: usize = 50 * 1024 * 1024;
const EMPTY_SCENE: &str = "{\n  \"type\": \"excalidraw\",\n  \"version\": 2,\n  \"source\": \"typserif\",\n  \"elements\": [],\n  \"appState\": { \"viewBackgroundColor\": \"#ffffff\" },\n  \"files\": {}\n}\n";

pub fn is_drawing_file(path: &str) -> bool {
    path.to_lowercase().ends_with(DRAWING_EXTENSION)
}

fn drawing_path(app: &AppHandle, store: &Store, path: &str) -> Result<PathBuf, String> {
    if !is_drawing_file(path) {
        return Err("Not a drawing file".to_string());
    }
    workspace_path(app, store, path)
}

fn join_path(parent: &str, name: &str) -> String {
    if parent.is_empty() {
        name.to_string()
    } else {
        format!("{}/{}", parent.trim_end_matches('/'), name)
    }
}

#[tauri::command]
pub fn create_drawing_entry(app: AppHandle, store: State<'_, Store>, parent: String, name: String) -> Result<String, String> {
    let mut name = name.trim().replace(['/', '\\'], "-");
    if name.is_empty() {
        return Err("Drawing name cannot be empty".to_string());
    }
    if !is_drawing_file(&name) {
        name.push_str(DRAWING_EXTENSION);
    }
    let path = join_path(&parent, &name);
    let full = workspace_path(&app, &store, &path)?;
    if full.exists() {
        return Err(format!("'{}' already exists", name));
    }
    if let Some(folder) = full.parent() {
        std::fs::create_dir_all(folder).map_err(|e| e.to_string())?;
    }
    std::fs::write(&full, EMPTY_SCENE).map_err(|e| e.to_string())?;
    Ok(path)
}

#[tauri::command]
pub fn read_drawing(app: AppHandle, store: State<'_, Store>, path: String) -> Result<String, String> {
    let full = drawing_path(&app, &store, &path)?;
    match std::fs::read_to_string(&full) {
        Ok(text) if text.trim().is_empty() => Ok(EMPTY_SCENE.to_string()),
        Ok(text) => Ok(text),
        Err(error) => Err(format!("Could not open the drawing: {}", error)),
    }
}

#[tauri::command]
pub fn save_drawing(
    app: AppHandle,
    store: State<'_, Store>,
    path: String,
    scene: String,
) -> Result<(), String> {
    if scene.len() > MAX_SCENE_BYTES {
        return Err("The drawing is too large to save".to_string());
    }
    let full = drawing_path(&app, &store, &path)?;
    std::fs::write(&full, scene).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn read_scene_file(source: String) -> Result<String, String> {
    let lower = source.to_lowercase();
    if !is_drawing_file(&lower) && !lower.ends_with(".json") {
        return Err("Choose an .excalidraw file".to_string());
    }
    let size = std::fs::metadata(&source).map_err(|e| e.to_string())?.len();
    if size as usize > MAX_SCENE_BYTES {
        return Err("The drawing is too large to add".to_string());
    }
    std::fs::read_to_string(&source).map_err(|e| e.to_string())
}

fn library_file(app: &AppHandle) -> Result<PathBuf, String> {
    let folder = app.path().app_data_dir().map_err(|e| e.to_string())?;
    std::fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
    Ok(folder.join(LIBRARY_FILE))
}

#[tauri::command]
pub fn read_drawing_library(app: AppHandle) -> Result<String, String> {
    let file = library_file(&app)?;
    Ok(std::fs::read_to_string(file).unwrap_or_else(|_| "[]".to_string()))
}

#[tauri::command]
pub fn save_drawing_library(app: AppHandle, items: String) -> Result<(), String> {
    serde_json::from_str::<serde_json::Value>(&items).map_err(|_| "The shape library could not be read".to_string())?;
    std::fs::write(library_file(&app)?, items).map_err(|e| e.to_string())
}
