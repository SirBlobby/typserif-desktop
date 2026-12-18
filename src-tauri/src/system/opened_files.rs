use std::path::{Path, PathBuf};
use std::sync::Mutex;

use tauri::{AppHandle, Emitter, Manager, State};

use crate::db::Store;
use crate::drive::shortcuts::{create_shortcut, SHORTCUT_PREFIX};
use crate::drive::workspace::{is_document_file, is_project_dir, workspace_root};

const REQUESTED_EVENT: &str = "opened-files://requested";

#[derive(Default)]
pub struct OpenedFiles {
    waiting: Mutex<Vec<String>>,
}

fn relative_to(file: &Path, folder: &Path) -> Option<String> {
    let inner = file.strip_prefix(folder).ok()?;
    let parts: Vec<String> = inner.components().map(|part| part.as_os_str().to_string_lossy().to_string()).collect();
    if parts.is_empty() { None } else { Some(parts.join("/")) }
}

fn canonical(path: &Path) -> Option<PathBuf> {
    std::fs::canonicalize(path).ok()
}

fn project_or_file(file: PathBuf) -> PathBuf {
    let project = file.ancestors().skip(1).find(|folder| is_project_dir(folder)).map(Path::to_path_buf);
    project.unwrap_or(file)
}

fn target_path(app: &AppHandle, store: &Store, file: &Path) -> Result<String, String> {
    let found = canonical(file).ok_or_else(|| format!("'{}' could not be found", file.display()))?;
    let file = project_or_file(found);
    let root = workspace_root(app, store)?;
    if let Some(relative) = canonical(&root).and_then(|root| relative_to(&file, &root)) {
        return Ok(relative);
    }
    for shortcut in store.shortcuts()? {
        if let Some(relative) = canonical(Path::new(&shortcut.path)).and_then(|folder| relative_to(&file, &folder)) {
            return Ok(format!("{SHORTCUT_PREFIX}{}/{relative}", shortcut.id));
        }
    }
    let folder = file.parent().ok_or("The file has no folder")?;
    let name = file.file_name().ok_or("The file has no name")?.to_string_lossy().to_string();
    let shortcut = create_shortcut(store, folder.to_string_lossy().to_string())?;
    Ok(format!("{SHORTCUT_PREFIX}{}/{name}", shortcut.id))
}

pub fn request(app: &AppHandle, files: Vec<PathBuf>) {
    let Some(store) = app.try_state::<Store>() else { return };
    let targets: Vec<String> = files
        .iter()
        .filter(|file| is_document_file(&file.to_string_lossy()))
        .filter_map(|file| target_path(app, &store, file).ok())
        .collect();
    if targets.is_empty() {
        return;
    }
    if let Ok(mut waiting) = app.state::<OpenedFiles>().waiting.lock() {
        waiting.extend(targets);
    }
    crate::system::tray::show_main_window(app);
    let _ = app.emit(REQUESTED_EVENT, ());
}

pub fn from_arguments(arguments: &[String], folder: &Path) -> Vec<PathBuf> {
    arguments.iter().skip(1).filter(|argument| !argument.starts_with('-')).map(|argument| folder.join(argument)).collect()
}

#[tauri::command]
pub fn take_opened_files(state: State<'_, OpenedFiles>) -> Vec<String> {
    state.waiting.lock().map(|mut waiting| std::mem::take(&mut *waiting)).unwrap_or_default()
}
