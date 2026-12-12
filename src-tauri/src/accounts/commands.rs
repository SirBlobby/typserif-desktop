use tauri::{AppHandle, State};

use crate::db::Store;
use crate::cloud::sync::Account;
use crate::drive::workspace::{load_settings, save_settings};
use crate::cloud::socket::WsState;
use crate::{packages::server as server_packages, accounts::spaces, cloud::sync};

#[tauri::command(async)]
pub fn cloud_check_compatibility(server_url: String) -> sync::CompatibilityStatus {
    let server_url = server_url.trim_end_matches('/').to_string();
    sync::check_compatibility(&server_url)
}

#[tauri::command(async)]
pub fn cloud_login(
    app: AppHandle,
    store: State<'_, Store>,
    ws_state: State<'_, WsState>,
    server_url: String,
    code: String,
) -> Result<Account, String> {
    let server_url = server_url.trim_end_matches('/').to_string();
    let device_name = format!("Typserif Desktop ({})", std::env::consts::OS);
    let response = sync::login_with_code(&server_url, &code, &device_name)?;

    let mut settings = load_settings(&app, &store)?;
    settings.server_url = server_url.clone();
    settings.device_token = Some(response.token.clone());
    settings.account_email = Some(response.email.clone());
    settings.account_username = Some(response.username.clone());
    save_settings(&store, &settings)?;
    crate::accounts::saved::activate(&store, &mut settings)?;
    spaces::set_active_space(None);

    ws_state.stop(&app);
    ws_state.start(app, server_url, response.token);

    Ok(Account {
        user_id: response.user_id,
        username: response.username,
        email: response.email,
    })
}

#[tauri::command(async)]
pub fn cloud_sign_in_url(server_url: String) -> String {
    sync::sign_in_url(&server_url)
}

#[tauri::command(async)]
pub fn cloud_logout(
    app: AppHandle,
    store: State<'_, Store>,
    ws_state: State<'_, WsState>,
) -> Result<(), String> {
    let mut settings = load_settings(&app, &store)?;
    if let Some(token) = &settings.device_token {
        let _ = sync::logout(&settings.server_url, token);
    }

    crate::accounts::saved::forget_active(&mut settings);
    save_settings(&store, &settings)?;

    ws_state.stop(&app);
    spaces::set_active_space(None);
    server_packages::forget_downloads(&app);

    Ok(())
}

#[tauri::command(async)]
pub fn cloud_ws_start(app: AppHandle, store: State<'_, Store>, ws_state: State<'_, WsState>) -> Result<(), String> {
    let settings = load_settings(&app, &store)?;
    if let Some(token) = settings.device_token {
        ws_state.start(app, settings.server_url, token);
    }
    Ok(())
}

#[tauri::command(async)]
pub fn cloud_ws_stop(app: AppHandle, ws_state: State<'_, WsState>) -> Result<(), String> {
    ws_state.stop(&app);
    Ok(())
}

#[tauri::command(async)]
pub fn cloud_ws_status(ws_state: State<'_, WsState>) -> Result<String, String> {
    Ok(ws_state.status())
}

#[tauri::command(async)]
pub fn cloud_account(app: AppHandle, store: State<'_, Store>) -> Result<Option<Account>, String> {
    let settings = load_settings(&app, &store)?;
    let Some(token) = settings.device_token else {
        return Ok(None);
    };

    Ok(sync::me(&settings.server_url, &token).ok())
}
