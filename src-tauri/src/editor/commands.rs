use tauri::{AppHandle, State};

use crate::db::Store;
use crate::editor::lsp::{LspHandle, LspState};
use crate::drive::workspace::resolve_target;

#[tauri::command]
pub fn lsp_start(
    app: AppHandle,
    store: State<'_, Store>,
    state: State<'_, LspState>,
    path: String,
) -> Result<LspHandle, String> {
    let target = resolve_target(&app, &store, &path)?;
    state.start(&app, &target.root, &target.entrypoint)
}

#[tauri::command]
pub fn lsp_send(state: State<'_, LspState>, message: String) -> Result<(), String> {
    state.send(&message)
}

#[tauri::command]
pub fn lsp_stop(state: State<'_, LspState>) {
    state.stop();
}

#[tauri::command]
pub fn lsp_running(state: State<'_, LspState>) -> bool {
    state.is_running()
}
