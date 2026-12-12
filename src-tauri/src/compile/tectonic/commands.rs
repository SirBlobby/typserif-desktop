use serde::Serialize;
use tauri::AppHandle;

use super::{engine, install};

#[derive(Serialize)]
pub struct LatexEngineStatus {
    supported: bool,
    installed: bool,
    version: &'static str,
}

#[tauri::command]
pub fn latex_engine_status() -> LatexEngineStatus {
    LatexEngineStatus { supported: install::is_supported(), installed: engine().is_some(), version: install::VERSION }
}

#[tauri::command(async)]
pub fn install_latex_engine(app: AppHandle) -> Result<(), String> {
    install::install(&app)
}

#[tauri::command(async)]
pub fn remove_latex_engine(app: AppHandle) -> Result<(), String> {
    install::remove(&app)
}
