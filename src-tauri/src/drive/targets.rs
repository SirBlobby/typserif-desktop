use base64::{engine::general_purpose::STANDARD as BASE64, Engine as _};
use serde::Serialize;
use tauri::{AppHandle, State};

use crate::db::Store;
use crate::drive::workspace::{FileEntry, is_project_dir, is_text_file, list_files, project_file_path, read_target_files, resolve_target};
use crate::{compile::compiler, compile::pandoc};

#[derive(Serialize)]
pub struct FilePayload {
    pub path: String,
    pub is_text: bool,
    pub content: String,
}

#[derive(Serialize)]
pub struct TargetInfo {
    pub path: String,
    pub entrypoint: String,
    pub standalone: bool,
    pub is_project: bool,
    pub cloud_project_id: Option<String>,
    pub files: Vec<FileEntry>,
}

#[tauri::command(async)]
pub fn target_info(app: AppHandle, store: State<'_, Store>, path: String) -> Result<TargetInfo, String> {
    let target = resolve_target(&app, &store, &path)?;

    if target.standalone {
        let size = std::fs::metadata(target.root.join(&target.entrypoint))
            .map(|m| m.len())
            .unwrap_or(0);
        return Ok(TargetInfo {
            path,
            entrypoint: target.entrypoint.clone(),
            standalone: true,
            is_project: false,
            cloud_project_id: None,
            files: vec![FileEntry {
                path: target.entrypoint.clone(),
                name: target.entrypoint,
                is_dir: false,
                is_text: true,
                size,
            }],
        });
    }

    let meta = store.meta(&path)?;
    Ok(TargetInfo {
        path,
        entrypoint: target.entrypoint,
        standalone: false,
        is_project: is_project_dir(&target.root),
        cloud_project_id: meta.cloud_project_id,
        files: list_files(&target.root)?,
    })
}

#[tauri::command]
pub fn read_target_file(
    app: AppHandle,
    store: State<'_, Store>,
    path: String,
    file: String,
) -> Result<FilePayload, String> {
    let target = resolve_target(&app, &store, &path)?;
    let full = project_file_path(&target.root, &file)?;
    let bytes = std::fs::read(&full).map_err(|e| e.to_string())?;

    let is_text = is_text_file(&file);
    Ok(FilePayload {
        path: file,
        is_text,
        content: if is_text {
            String::from_utf8_lossy(&bytes).to_string()
        } else {
            BASE64.encode(&bytes)
        },
    })
}

#[tauri::command]
pub fn write_target_file(
    app: AppHandle,
    store: State<'_, Store>,
    path: String,
    file: String,
    content: String,
) -> Result<(), String> {
    let target = resolve_target(&app, &store, &path)?;
    let full = project_file_path(&target.root, &file)?;
    if let Some(dir) = full.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    std::fs::write(&full, content).map_err(|e| e.to_string())
}

fn free_file_name(root: &std::path::Path, file: &str) -> Result<String, String> {
    let (stem, extension) = match file.rfind('.') {
        Some(dot) if dot > 0 => (&file[..dot], &file[dot..]),
        _ => (file, ""),
    };
    let mut candidate = file.to_string();
    let mut copy = 2;
    while project_file_path(root, &candidate)?.exists() {
        candidate = format!("{stem}-{copy}{extension}");
        copy += 1;
    }
    Ok(candidate)
}

#[tauri::command(async)]
pub fn write_target_bytes(app: AppHandle, store: State<'_, Store>, path: String, file: String, data: String) -> Result<String, String> {
    use base64::Engine as _;
    let bytes = base64::engine::general_purpose::STANDARD.decode(data.as_bytes()).map_err(|e| e.to_string())?;
    let target = resolve_target(&app, &store, &path)?;
    let name = free_file_name(&target.root, &file)?;
    let full = project_file_path(&target.root, &name)?;
    if let Some(dir) = full.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    std::fs::write(&full, bytes).map_err(|e| e.to_string())?;
    Ok(name)
}

#[tauri::command(async)]
pub fn merge_texts(base: String, local: String, other: String) -> Option<String> {
    diffy::merge(&base, &local, &other).ok()
}

#[tauri::command]
pub fn set_target_entrypoint(
    app: AppHandle,
    store: State<'_, Store>,
    path: String,
    entrypoint: String,
) -> Result<(), String> {
    let target = resolve_target(&app, &store, &path)?;
    if target.standalone {
        return Err("A standalone document is its own entrypoint".to_string());
    }
    let mut meta = store.meta(&path)?;
    meta.entrypoint = entrypoint;
    store.save_meta(&path, &meta)
}

#[tauri::command(async)]
pub fn export_target(
    app: AppHandle,
    store: State<'_, Store>,
    path: String,
    format: String,
    destination: String,
    source_file: Option<String>,
) -> Result<String, String> {
    let target = resolve_target(&app, &store, &path)?;

    if format == "typ" {
        let source = source_file.unwrap_or_else(|| target.entrypoint.clone());
        std::fs::copy(target.root.join(&source), &destination).map_err(|e| e.to_string())?;
        return Ok(destination);
    }

    if let Some(pandoc_format) = format.strip_prefix("pandoc-") {
        pandoc::export(&target.root, &target.entrypoint, pandoc_format, &destination)?;
        return Ok(destination);
    }

    let files = read_target_files(&app, &store, &target)?;

    let bytes = match format.as_str() {
        "pdf" => compiler::export_pdf(target.entrypoint, files),
        "png" => compiler::export_png(target.entrypoint, files),
        "svg" => compiler::export_svg(target.entrypoint, files),
        "html" => compiler::export_html(target.entrypoint, files),
        other => return Err(format!("Unsupported export format '{}'", other)),
    }
    .map_err(|diagnostics| {
        diagnostics
            .into_iter()
            .map(|d| d.message)
            .collect::<Vec<_>>()
            .join("; ")
    })?;

    std::fs::write(&destination, bytes).map_err(|e| e.to_string())?;
    Ok(destination)
}

#[tauri::command(async)]
pub fn render_target_png(
    app: AppHandle,
    store: State<'_, Store>,
    path: String,
) -> Result<Vec<u8>, String> {
    let target = resolve_target(&app, &store, &path)?;
    let files = read_target_files(&app, &store, &target)?;

    compiler::export_png(target.entrypoint, files).map_err(|diagnostics| {
        diagnostics
            .into_iter()
            .map(|d| d.message)
            .collect::<Vec<_>>()
            .join("; ")
    })
}

#[cfg(test)]
mod tests {
    use super::merge_texts;

    fn merge(local: &str, other: &str) -> Option<String> {
        merge_texts("one\ntwo\nthree\nfour\nfive\n".to_string(), local.to_string(), other.to_string())
    }

    #[test]
    fn separate_changes_are_combined_and_clashes_are_refused() {
        let local = "ONE\ntwo\nthree\nfour\nfive\n";
        assert_eq!(merge(local, "one\ntwo\nthree\nfour\nFIVE\n").as_deref(), Some("ONE\ntwo\nthree\nfour\nFIVE\n"));
        assert_eq!(merge(local, "1\ntwo\nthree\nfour\nfive\n"), None);
    }
}
