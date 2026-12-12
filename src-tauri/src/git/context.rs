use std::path::{Path, PathBuf};
use std::time::Duration;

use tauri::{AppHandle, Manager};

use super::accounts::GitAccount;
use super::remote::Provider;
use super::repo_url::RepoUrl;
use super::ssh_key;
use crate::db::Store;
use crate::drive::workspace::content_hash;

const CACHE_FOLDER: &str = "git";
const CACHE_NAME_LENGTH: usize = 32;
const UNUSED_CACHE_AGE: Duration = Duration::from_secs(7 * 24 * 60 * 60);

pub struct GitContext {
    pub accounts: Vec<GitAccount>,
    pub app_key: PathBuf,
    cache_root: PathBuf,
}

fn cache_root(app: &AppHandle) -> Result<PathBuf, String> {
    let directory = app.path().app_cache_dir().map_err(|error| error.to_string())?;
    Ok(directory.join(CACHE_FOLDER))
}

impl GitContext {
    pub fn load(app: &AppHandle, store: &Store) -> Result<Self, String> {
        Ok(Self {
            accounts: store.git_accounts()?,
            app_key: ssh_key::key_path(app)?,
            cache_root: cache_root(app)?,
        })
    }

    pub fn account_for(&self, provider: Provider, url: &RepoUrl) -> Option<&GitAccount> {
        self.accounts.iter().find(|account| account.matches(provider, url))
    }

    pub fn cache_dir(&self, project_path: &str, url: &RepoUrl, branch: &str) -> PathBuf {
        let name = content_hash(format!("{project_path}\n{}\n{branch}", url.text).as_bytes());
        self.cache_root.join(&name[..CACHE_NAME_LENGTH])
    }
}

fn is_unused(path: &Path) -> bool {
    let modified = path.metadata().and_then(|metadata| metadata.modified()).ok();
    modified.and_then(|time| time.elapsed().ok()).is_some_and(|age| age > UNUSED_CACHE_AGE)
}

pub fn remove_unused_caches(app: &AppHandle) {
    let Some(entries) = cache_root(app).ok().and_then(|root| std::fs::read_dir(root).ok()) else {
        return;
    };
    for path in entries.flatten().map(|entry| entry.path()).filter(|path| is_unused(path)) {
        let _ = if path.is_dir() { std::fs::remove_dir_all(&path) } else { std::fs::remove_file(&path) };
    }
}
