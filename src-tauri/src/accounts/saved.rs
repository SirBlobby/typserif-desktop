use std::sync::RwLock;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, State};

use crate::db::Store;
use crate::drive::workspace::{load_settings, save_settings, Settings};
use crate::cloud::socket::WsState;
use crate::{packages::server as server_packages, accounts::spaces, cloud::sync};

static ACTIVE_KEY: RwLock<Option<String>> = RwLock::new(None);

#[derive(Serialize, Deserialize, Clone)]
pub struct SavedAccount {
    pub server_url: String,
    pub device_token: String,
    pub email: String,
    pub username: String,
}

#[derive(Serialize)]
pub struct AccountSummary {
    pub key: String,
    pub server_url: String,
    pub email: String,
    pub username: String,
    pub active: bool,
}

pub fn account_key(server_url: &str, email: &str) -> String {
    format!("{}#{}", server_url.trim_end_matches('/'), email.to_lowercase())
}

impl SavedAccount {
    fn key(&self) -> String {
        account_key(&self.server_url, &self.email)
    }
}

pub fn active_key() -> Option<String> {
    ACTIVE_KEY.read().ok().and_then(|key| key.clone())
}

fn active_from(settings: &Settings) -> Option<SavedAccount> {
    Some(SavedAccount {
        server_url: settings.server_url.clone(),
        device_token: settings.device_token.clone()?,
        email: settings.account_email.clone()?,
        username: settings.account_username.clone().unwrap_or_default(),
    })
}

fn remember(settings: &mut Settings, account: SavedAccount) {
    let key = account.key();
    settings.saved_accounts.retain(|saved| saved.key() != key);
    settings.saved_accounts.push(account);
}

pub fn activate(store: &Store, settings: &mut Settings) -> Result<(), String> {
    let active = active_from(settings);
    let key = active.as_ref().map(SavedAccount::key);
    if let Some(account) = active {
        remember(settings, account);
        save_settings(store, settings)?;
    }
    if let Some(key) = &key {
        store.claim_unowned_links(key)?;
    }
    if let Ok(mut current) = ACTIVE_KEY.write() {
        *current = key;
    }
    Ok(())
}

pub fn forget_active(settings: &mut Settings) {
    if let Some(account) = active_from(settings) {
        let key = account.key();
        settings.saved_accounts.retain(|saved| saved.key() != key);
    }
    settings.device_token = None;
    settings.account_email = None;
    settings.account_username = None;
    if let Ok(mut current) = ACTIVE_KEY.write() {
        *current = None;
    }
}

#[tauri::command]
pub fn cloud_saved_accounts(app: AppHandle, store: State<'_, Store>) -> Result<Vec<AccountSummary>, String> {
    let settings = load_settings(&app, &store)?;
    let active = active_key();
    Ok(settings
        .saved_accounts
        .iter()
        .map(|saved| AccountSummary {
            key: saved.key(),
            server_url: saved.server_url.clone(),
            email: saved.email.clone(),
            username: saved.username.clone(),
            active: active.as_deref() == Some(saved.key().as_str()),
        })
        .collect())
}

#[tauri::command(async)]
pub fn cloud_switch_account(app: AppHandle, store: State<'_, Store>, ws_state: State<'_, WsState>, key: String) -> Result<(), String> {
    let mut settings = load_settings(&app, &store)?;
    let account = settings.saved_accounts.iter().find(|saved| saved.key() == key).cloned().ok_or("That account is no longer saved")?;
    settings.server_url = account.server_url.clone();
    settings.device_token = Some(account.device_token.clone());
    settings.account_email = Some(account.email);
    settings.account_username = Some(account.username);
    save_settings(&store, &settings)?;
    activate(&store, &mut settings)?;

    ws_state.stop(&app);
    spaces::set_active_space(None);
    server_packages::forget_downloads(&app);
    ws_state.start(app, account.server_url, account.device_token);
    Ok(())
}

#[tauri::command(async)]
pub fn cloud_forget_account(app: AppHandle, store: State<'_, Store>, key: String) -> Result<(), String> {
    if active_key().as_deref() == Some(key.as_str()) {
        return Err("Sign out of the account you are using from the account menu".to_string());
    }
    let mut settings = load_settings(&app, &store)?;
    if let Some(saved) = settings.saved_accounts.iter().find(|saved| saved.key() == key) {
        let _ = sync::logout(&saved.server_url, &saved.device_token);
    }
    settings.saved_accounts.retain(|saved| saved.key() != key);
    save_settings(&store, &settings)
}
