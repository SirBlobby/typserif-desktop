use serde::Deserialize;

use super::context::GitContext;
use super::remote::{ssh, Provider};
use super::repo_url::{clean_branch, clean_excluded_paths, clean_folder, clean_token, clean_username, RepoUrl};
use super::storage::GitLink;

#[derive(Deserialize)]
pub struct LinkRequest {
    pub provider: Provider,
    pub repo_url: String,
    pub branch: String,
    pub folder: Option<String>,
    pub username: Option<String>,
    pub token: Option<String>,
    pub host_key: Option<String>,
    pub use_app_key: bool,
    pub excluded_paths: Option<Vec<String>>,
    pub replace_project_files: Option<bool>,
}

#[derive(Deserialize)]
pub struct LinkUpdate {
    pub username: Option<String>,
    pub token: Option<String>,
    pub host_key: Option<String>,
    pub use_app_key: Option<bool>,
    pub use_account: Option<bool>,
    pub excluded_paths: Option<Vec<String>>,
}

fn clean_host_key(host_key: Option<&str>) -> Result<Option<String>, String> {
    let host_key = host_key.map(str::trim).filter(|host_key| !host_key.is_empty());
    if host_key.is_some_and(|host_key| !ssh::is_host_key(host_key)) {
        return Err("The server key is not readable. Check the server key again.".to_string());
    }
    Ok(host_key.map(str::to_string))
}

pub fn link_from_request(project_path: &str, request: &LinkRequest, context: &GitContext) -> Result<GitLink, String> {
    let url = RepoUrl::parse_any(&request.repo_url)?;
    let provider = request.provider;
    provider.check_address(&url)?;
    let is_ssh = provider == Provider::Ssh;
    let host_key = clean_host_key(request.host_key.as_deref())?.filter(|_| is_ssh);
    if is_ssh && host_key.is_none() {
        return Err("Check the server key and trust it first".to_string());
    }
    let token = clean_token(request.token.as_deref()).filter(|_| !is_ssh);
    let uses_account = token.is_none() && context.account_for(provider, &url).is_some();
    Ok(GitLink {
        project_path: project_path.to_string(),
        provider,
        url,
        branch: clean_branch(&request.branch)?,
        folder: clean_folder(request.folder.as_deref().unwrap_or_default())?,
        username: clean_username(request.username.as_deref()),
        token,
        uses_account,
        host_key,
        use_app_key: is_ssh && request.use_app_key,
        excluded_paths: clean_excluded_paths(request.excluded_paths.as_deref().unwrap_or_default())?,
        base_commit: None,
        last_synced_at: None,
    })
}

pub fn apply_update(link: &mut GitLink, update: &LinkUpdate, context: &GitContext) -> Result<(), String> {
    if let Some(username) = &update.username {
        link.username = clean_username(Some(username));
    }
    if let Some(token) = &update.token {
        link.token = clean_token(Some(token));
        link.uses_account = false;
    }
    if link.provider == Provider::Ssh {
        link.host_key = clean_host_key(update.host_key.as_deref())?.or(link.host_key.take());
        link.use_app_key = update.use_app_key.unwrap_or(link.use_app_key);
    }
    if update.use_account == Some(true) {
        if context.account_for(link.provider, &link.url).is_none() {
            return Err("Connect an account for this server in Settings, Git first".to_string());
        }
        link.token = None;
        link.uses_account = true;
    }
    if let Some(excluded_paths) = &update.excluded_paths {
        link.excluded_paths = clean_excluded_paths(excluded_paths)?;
    }
    Ok(())
}
