use serde::Deserialize;
use tauri::State;

use super::accounts::{AccountView, GitAccount};
use super::remote::{self, Provider};
use super::repo_url::{clean_token, clean_username, RepoUrl};
use crate::db::Store;

#[derive(Deserialize)]
pub struct AccountRequest {
    pub provider: Provider,
    pub server: String,
    pub username: Option<String>,
    pub token: String,
}

#[tauri::command]
pub fn git_accounts(store: State<'_, Store>) -> Result<Vec<AccountView>, String> {
    Ok(store.git_accounts()?.iter().map(GitAccount::view).collect())
}

#[tauri::command(async)]
pub fn git_connect(store: State<'_, Store>, request: AccountRequest) -> Result<AccountView, String> {
    let token = clean_token(Some(&request.token)).ok_or("Paste an access token")?;
    let server = RepoUrl::parse_server(&request.server)?;
    let username = match request.provider {
        Provider::Github | Provider::Gitlab => remote::token_owner(request.provider, &server, &token)?,
        Provider::Generic => clean_username(request.username.as_deref()).ok_or("Enter your user name on this server")?,
        Provider::Ssh => return Err("SSH uses keys instead of accounts".to_string()),
    };
    let account = GitAccount { provider: request.provider, server: server.text, username, token };
    let view = account.view();
    store.add_git_account(account)?;
    Ok(view)
}

#[tauri::command]
pub fn git_disconnect(store: State<'_, Store>, provider: Provider, server: String) -> Result<(), String> {
    store.remove_git_account(provider, &server)
}
