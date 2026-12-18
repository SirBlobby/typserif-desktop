pub mod cloud;
mod discover;
mod folder_change;
pub mod layout;
mod pass;
mod reconcile;
pub mod records;
mod space;

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::Duration;

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State};

use crate::db::Store;
use crate::cloud::linked_sync::background::BackgroundSync;
use crate::drive::workspace::{load_settings, save_settings};
use space::MirrorReport;

const INTERVAL: Duration = Duration::from_secs(300);
const FIRST_RUN_DELAY: Duration = Duration::from_secs(15);
const FINISHED_EVENT: &str = "mirror://finished";

#[derive(Default)]
pub struct MirrorState {
    running: AtomicBool,
    last: Mutex<Option<(String, MirrorReport)>>,
}

#[derive(Serialize)]
pub struct MirrorStatus {
    folder: Option<String>,
    running: bool,
    last_run_at: Option<String>,
    last_report: Option<MirrorReport>,
}

fn checked_folder(folder: &str) -> Result<String, String> {
    let folder = folder.trim().trim_matches('/').to_string();
    if folder.is_empty() {
        return Err("Choose a folder inside the workspace".to_string());
    }
    if folder.split('/').any(|part| part == ".." || part == "." || part.is_empty()) {
        return Err("The folder must be a path inside the workspace, such as Typserif".to_string());
    }
    Ok(folder)
}

fn run_once(app: &AppHandle) -> Result<Option<MirrorReport>, String> {
    let store = app.state::<Store>();
    let settings = load_settings(app, &store)?;
    let (Some(folder), Some(token)) = (settings.mirror_folder.clone(), settings.device_token.clone()) else {
        return Ok(None);
    };
    let state = app.state::<MirrorState>();
    if state.running.swap(true, Ordering::SeqCst) {
        return Ok(None);
    }
    let report = pass::run(app, &store, &settings.server_url, &token, &folder);
    if let Ok(mut last) = state.last.lock() {
        *last = Some((chrono::Utc::now().to_rfc3339(), report.clone()));
    }
    state.running.store(false, Ordering::SeqCst);
    let _ = app.emit(FINISHED_EVENT, &report);
    Ok(Some(report))
}

pub fn start(app: &AppHandle) {
    let app = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(FIRST_RUN_DELAY);
        loop {
            let _ = run_once(&app);
            std::thread::sleep(INTERVAL);
        }
    });
}

#[tauri::command]
pub fn mirror_status(app: AppHandle, store: State<'_, Store>, state: State<'_, MirrorState>) -> Result<MirrorStatus, String> {
    let settings = load_settings(&app, &store)?;
    let last = state.last.lock().ok().and_then(|last| last.clone());
    Ok(MirrorStatus {
        folder: settings.mirror_folder,
        running: state.running.load(Ordering::SeqCst),
        last_run_at: last.as_ref().map(|(at, _)| at.clone()),
        last_report: last.map(|(_, report)| report),
    })
}

fn change_folder(app: &AppHandle, store: &Store, from: &str, to: &str) -> Result<(), String> {
    let state = app.state::<MirrorState>();
    if state.running.swap(true, Ordering::SeqCst) {
        return Err("A sync is running. Try again when it finishes".to_string());
    }
    let moved = folder_change::move_sync_folder(app, store, from, to);
    state.running.store(false, Ordering::SeqCst);
    moved
}

#[tauri::command]
pub fn set_mirror_folder(app: AppHandle, store: State<'_, Store>, folder: Option<String>) -> Result<(), String> {
    let mut settings = load_settings(&app, &store)?;
    let folder = match folder {
        Some(folder) => Some(checked_folder(&folder)?),
        None => None,
    };
    if let (Some(from), Some(to)) = (settings.mirror_folder.as_deref(), folder.as_deref()) {
        if from != to {
            change_folder(&app, &store, from, to)?;
        }
    }
    settings.mirror_folder = folder;
    if settings.mirror_folder.is_some() && !settings.background_sync {
        settings.background_sync = true;
        app.state::<BackgroundSync>().set_enabled(&app, true);
    }
    save_settings(&store, &settings)
}

#[tauri::command(async)]
pub fn run_mirror_now(app: AppHandle) -> Result<Option<MirrorReport>, String> {
    run_once(&app)
}
