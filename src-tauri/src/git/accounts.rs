use rusqlite::{params, OptionalExtension};
use serde::{Deserialize, Serialize};

use super::remote::Provider;
use super::repo_url::RepoUrl;
use crate::db::Store;

const ACCOUNTS_SETTING: &str = "git_accounts";
const OLD_ACCOUNT_SETTING: &str = "github";
const GITHUB_SERVER: &str = "https://github.com";

#[derive(Serialize, Deserialize, Clone)]
pub struct GitAccount {
    pub provider: Provider,
    pub server: String,
    pub username: String,
    pub token: String,
}

#[derive(Serialize)]
pub struct AccountView {
    pub provider: Provider,
    pub server: String,
    pub username: String,
}

#[derive(Deserialize)]
struct OldAccount {
    username: String,
    token: String,
}

impl GitAccount {
    pub fn matches(&self, provider: Provider, url: &RepoUrl) -> bool {
        self.provider == provider && RepoUrl::parse_server(&self.server).is_ok_and(|server| server.is_same_server(url))
    }

    pub fn view(&self) -> AccountView {
        AccountView { provider: self.provider, server: self.server.clone(), username: self.username.clone() }
    }
}

impl Store {
    fn git_setting(&self, key: &str) -> Result<Option<String>, String> {
        self.with(|connection| {
            connection
                .query_row("SELECT value FROM settings WHERE key = ?1", params![key], |row| row.get(0))
                .optional()
        })
    }

    pub fn git_accounts(&self) -> Result<Vec<GitAccount>, String> {
        if let Some(saved) = self.git_setting(ACCOUNTS_SETTING)? {
            return Ok(serde_json::from_str(&saved).unwrap_or_default());
        }
        let old_account = self.git_setting(OLD_ACCOUNT_SETTING)?;
        Ok(old_account
            .and_then(|saved| serde_json::from_str::<OldAccount>(&saved).ok())
            .map(|old| GitAccount {
                provider: Provider::Github,
                server: GITHUB_SERVER.to_string(),
                username: old.username,
                token: old.token,
            })
            .into_iter()
            .collect())
    }

    fn save_git_accounts(&self, accounts: &[GitAccount]) -> Result<(), String> {
        let content = serde_json::to_string(accounts).map_err(|error| error.to_string())?;
        self.with(|connection| {
            connection.execute(
                "INSERT INTO settings (key, value) VALUES (?1, ?2) ON CONFLICT(key) DO UPDATE SET value = excluded.value",
                params![ACCOUNTS_SETTING, content],
            )?;
            connection.execute("DELETE FROM settings WHERE key = ?1", params![OLD_ACCOUNT_SETTING])?;
            Ok(())
        })
    }

    pub fn add_git_account(&self, account: GitAccount) -> Result<(), String> {
        let mut accounts = self.git_accounts()?;
        accounts.retain(|saved| saved.provider != account.provider || saved.server != account.server);
        accounts.push(account);
        self.save_git_accounts(&accounts)
    }

    pub fn remove_git_account(&self, provider: Provider, server: &str) -> Result<(), String> {
        let mut accounts = self.git_accounts()?;
        accounts.retain(|saved| saved.provider != provider || saved.server != server);
        self.save_git_accounts(&accounts)
    }
}
