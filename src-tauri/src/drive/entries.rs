use base64::{engine::general_purpose::STANDARD as BASE64, Engine as _};
use tauri::{AppHandle, State};

use crate::db::Store;
use crate::drive::workspace::{BrowseEntry, NEW_PROJECT_MAIN, ProjectMeta, browse, workspace_path};
use crate::{drive::assets, join_path, compile::latex, drive::shortcuts, drive::workspace};

#[tauri::command(async)]
pub fn browse_workspace(app: AppHandle, store: State<'_, Store>, path: String) -> Result<Vec<BrowseEntry>, String> {
    browse(&app, &store, &path)
}

pub fn parent_of(path: &str) -> String {
    match path.rsplit_once('/') {
        Some((parent, _)) => parent.to_string(),
        None => String::new(),
    }
}

#[tauri::command]
pub fn create_folder_entry(app: AppHandle, store: State<'_, Store>, parent: String, name: String) -> Result<String, String> {
    let path = join_path(&parent, name.trim());
    let full = workspace_path(&app, &store, &path)?;
    if full.exists() {
        return Err(format!("'{}' already exists", name));
    }
    std::fs::create_dir_all(&full).map_err(|e| e.to_string())?;
    Ok(path)
}

pub fn is_latex_language(language: &Option<String>) -> bool {
    language.as_deref() == Some("latex")
}

#[tauri::command]
pub fn create_document_entry(
    app: AppHandle,
    store: State<'_, Store>,
    parent: String,
    name: String,
    language: Option<String>,
) -> Result<String, String> {
    let mut name = name.trim().to_string();
    if name.is_empty() {
        return Err("Document name cannot be empty".to_string());
    }
    let extension = if is_latex_language(&language) { ".tex" } else { ".typ" };
    if !name.to_lowercase().ends_with(extension) {
        name.push_str(extension);
    }

    let path = join_path(&parent, &name);
    let full = workspace_path(&app, &store, &path)?;
    if full.exists() {
        return Err(format!("'{}' already exists", name));
    }
    if let Some(dir) = full.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }

    let title = &name[..name.len() - extension.len()];
    let starter = if is_latex_language(&language) {
        latex::LATEX_STARTER.replace("New Document", title)
    } else {
        format!("= {}\n\nStart writing here.\n", title)
    };
    std::fs::write(&full, starter).map_err(|e| e.to_string())?;

    Ok(path)
}

#[tauri::command]
pub fn create_project_entry(
    app: AppHandle,
    store: State<'_, Store>,
    parent: String,
    name: String,
    language: Option<String>,
) -> Result<String, String> {
    let name = name.trim().to_string();
    if name.is_empty() {
        return Err("Project name cannot be empty".to_string());
    }

    let path = join_path(&parent, &name);
    let full = workspace_path(&app, &store, &path)?;
    if full.exists() {
        return Err(format!("'{}' already exists", name));
    }

    std::fs::create_dir_all(&full).map_err(|e| e.to_string())?;
    let entrypoint = if is_latex_language(&language) {
        std::fs::write(full.join("main.tex"), latex::LATEX_STARTER.replace("New Document", &name))
            .map_err(|e| e.to_string())?;
        workspace::ensure_project_marker(&full)?;
        "main.tex"
    } else {
        std::fs::write(full.join("main.typ"), NEW_PROJECT_MAIN).map_err(|e| e.to_string())?;
        std::fs::write(full.join("typst.toml"), workspace::manifest_for(&name))
            .map_err(|e| e.to_string())?;
        "main.typ"
    };

    store.save_meta(
        &path,
        &ProjectMeta {
            entrypoint: entrypoint.to_string(),
            ..Default::default()
        },
    )?;

    Ok(path)
}

#[tauri::command]
pub fn rename_entry(app: AppHandle, store: State<'_, Store>, path: String, new_name: String) -> Result<String, String> {
    let new_name = new_name.trim();
    if new_name.is_empty() || new_name.contains('/') || new_name.contains('\\') {
        return Err("Invalid name".to_string());
    }
    shortcuts::ensure_not_root(&path)?;

    let from = workspace_path(&app, &store, &path)?;
    let target_path = join_path(&parent_of(&path), new_name);
    let to = workspace_path(&app, &store, &target_path)?;

    if to.exists() {
        return Err(format!("'{}' already exists", new_name));
    }
    std::fs::rename(&from, &to).map_err(|e| e.to_string())?;
    store.rename_project(&path, &target_path)?;
    store.move_tracked_paths(&path, &target_path)?;
    store.move_folder_colors(&path, &target_path)?;
    store.move_previews(&path, &target_path)?;
    Ok(target_path)
}

#[tauri::command]
pub fn set_folder_color(store: State<'_, Store>, path: String, color: Option<String>) -> Result<(), String> {
    let color = color.filter(|value| {
        value.len() == 7 && value.starts_with('#') && value[1..].chars().all(|c| c.is_ascii_hexdigit())
    });
    store.set_folder_color(&path, color.as_deref())
}

#[tauri::command]
pub fn delete_entry(app: AppHandle, store: State<'_, Store>, path: String) -> Result<(), String> {
    shortcuts::ensure_not_root(&path)?;
    let full = workspace_path(&app, &store, &path)?;
    if full.is_dir() {
        std::fs::remove_dir_all(&full).map_err(|e| e.to_string())?;
        store.forget_project(&path)?;
        store.forget_folder_colors(&path)?;
    } else {
        std::fs::remove_file(&full).map_err(|e| e.to_string())?;
    }
    crate::drive::tags::forget_paths(&store, &path)?;
    store.forget_previews(&path)
}

#[tauri::command]
pub fn move_entry(
    app: AppHandle,
    store: State<'_, Store>,
    path: String,
    destination: String,
) -> Result<String, String> {
    let name = path
        .rsplit('/')
        .next()
        .ok_or("Invalid path")?
        .to_string();

    let target_path = join_path(&destination, &name);
    if target_path == path {
        return Ok(path);
    }
    if destination == path || destination.starts_with(&format!("{}/", path)) {
        return Err("A folder cannot be moved into itself".to_string());
    }
    shortcuts::ensure_not_root(&path)?;

    let from = workspace_path(&app, &store, &path)?;
    let to = workspace_path(&app, &store, &target_path)?;

    if to.exists() {
        return Err(format!("'{}' already exists there", name));
    }
    if let Some(parent) = to.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }

    std::fs::rename(&from, &to).map_err(|e| e.to_string())?;
    store.rename_project(&path, &target_path)?;
    store.move_tracked_paths(&path, &target_path)?;
    store.move_folder_colors(&path, &target_path)?;
    store.move_previews(&path, &target_path)?;
    Ok(target_path)
}

#[tauri::command(async)]
pub fn duplicate_entry(
    app: AppHandle,
    store: State<'_, Store>,
    path: String,
) -> Result<String, String> {
    let full = workspace_path(&app, &store, &path)?;
    let parent = parent_of(&path);

    let name = path.rsplit('/').next().ok_or("Invalid path")?;
    let (stem, extension) = match name.rsplit_once('.') {
        Some((stem, ext)) if !stem.is_empty() => (stem.to_string(), format!(".{}", ext)),
        _ => (name.to_string(), String::new()),
    };

    let mut candidate = String::new();
    for index in 1..1000 {
        let suffix = if index == 1 {
            " copy".to_string()
        } else {
            format!(" copy {}", index)
        };
        let attempt = join_path(&parent, &format!("{}{}{}", stem, suffix, extension));
        if !workspace_path(&app, &store, &attempt)?.exists() {
            candidate = attempt;
            break;
        }
    }

    if candidate.is_empty() {
        return Err("Could not find a free name".to_string());
    }

    let to = workspace_path(&app, &store, &candidate)?;
    if full.is_dir() {
        assets::import_paths(&[full.to_string_lossy().to_string()], &to)?;
    } else {
        std::fs::copy(&full, &to).map_err(|e| e.to_string())?;
    }

    Ok(candidate)
}

#[tauri::command]
pub fn absolute_path(
    app: AppHandle,
    store: State<'_, Store>,
    path: String,
) -> Result<String, String> {
    Ok(workspace_path(&app, &store, &path)?
        .to_string_lossy()
        .to_string())
}

#[tauri::command]
pub fn upload_entry(
    app: AppHandle,
    store: State<'_, Store>,
    parent: String,
    name: String,
    base64_content: String,
) -> Result<String, String> {
    let path = join_path(&parent, &name);
    let full = workspace_path(&app, &store, &path)?;
    let bytes = BASE64
        .decode(base64_content.as_bytes())
        .map_err(|e| format!("Invalid file data: {}", e))?;
    if let Some(dir) = full.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    std::fs::write(&full, bytes).map_err(|e| e.to_string())?;
    Ok(path)
}
