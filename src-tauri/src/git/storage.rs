use std::collections::HashMap;

use rusqlite::{params, OptionalExtension, Row};
use serde::Serialize;

use super::accounts::GitAccount;
use super::context::GitContext;
use super::file_rules::FileRules;
use super::remote::{ssh, Provider, RemoteRepo, SshAccess};
use super::repo_url::RepoUrl;
use crate::db::Store;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SnapshotEntry {
    pub blob_sha: String,
    pub content_hash: String,
}

pub type Snapshot = HashMap<String, SnapshotEntry>;

#[derive(Default)]
pub struct SnapshotUpdate {
    pub saved: Vec<(String, SnapshotEntry)>,
    pub removed: Vec<String>,
}

pub struct GitLink {
    pub project_path: String,
    pub provider: Provider,
    pub url: RepoUrl,
    pub branch: String,
    pub folder: String,
    pub username: Option<String>,
    pub token: Option<String>,
    pub uses_account: bool,
    pub host_key: Option<String>,
    pub use_app_key: bool,
    pub excluded_paths: Vec<String>,
    pub base_commit: Option<String>,
    pub last_synced_at: Option<String>,
}

#[derive(Serialize)]
pub struct LinkView {
    pub provider: Provider,
    pub repo_url: String,
    pub branch: String,
    pub folder: String,
    pub username: Option<String>,
    pub has_token: bool,
    pub can_push: bool,
    pub account_username: Option<String>,
    pub fingerprint: Option<String>,
    pub use_app_key: bool,
    pub excluded_paths: Vec<String>,
    pub base_commit: Option<String>,
    pub last_synced_at: Option<String>,
}

const LINK_COLUMNS: &str = "project_path, repo_url, branch, folder, token, uses_account, excluded_paths, base_commit, \
                            last_synced_at, provider, username, host_key, use_app_key";

fn split_paths(stored: Option<String>) -> Vec<String> {
    stored
        .unwrap_or_default()
        .lines()
        .map(str::to_string)
        .filter(|line| !line.is_empty())
        .collect()
}

fn unreadable_link() -> String {
    "The saved Git link is damaged. Unlink and link the repository again.".to_string()
}

struct LinkRow {
    repo_url: String,
    provider: String,
    link: GitLink,
}

fn read_link_row(row: &Row<'_>) -> rusqlite::Result<LinkRow> {
    Ok(LinkRow {
        repo_url: row.get(1)?,
        provider: row.get(9)?,
        link: GitLink {
            project_path: row.get(0)?,
            url: RepoUrl::default(),
            provider: Provider::Github,
            branch: row.get(2)?,
            folder: row.get(3)?,
            token: row.get(4)?,
            uses_account: row.get(5)?,
            excluded_paths: split_paths(row.get(6)?),
            base_commit: row.get(7)?,
            last_synced_at: row.get(8)?,
            username: row.get(10)?,
            host_key: row.get(11)?,
            use_app_key: row.get(12)?,
        },
    })
}

impl LinkRow {
    fn into_link(self) -> Result<GitLink, String> {
        Ok(GitLink {
            url: RepoUrl::parse_any(&self.repo_url).map_err(|_| unreadable_link())?,
            provider: Provider::parse(&self.provider).ok_or_else(unreadable_link)?,
            ..self.link
        })
    }
}

impl GitLink {
    pub fn rules(&self) -> FileRules {
        FileRules::new(self.excluded_paths.clone())
    }

    fn account<'a>(&self, context: &'a GitContext) -> Option<&'a GitAccount> {
        context.account_for(self.provider, &self.url).filter(|_| self.uses_account)
    }

    pub fn remote(&self, context: &GitContext) -> RemoteRepo {
        let (username, token) = match self.account(context) {
            Some(account) => (Some(account.username.clone()), Some(account.token.clone())),
            None => (self.username.clone(), self.token.clone()),
        };
        RemoteRepo {
            provider: self.provider,
            url: self.url.clone(),
            branch: self.branch.clone(),
            folder: self.folder.clone(),
            username,
            token,
            ssh: self.host_key.clone().map(|host_key| SshAccess {
                host_key,
                app_key: self.use_app_key.then(|| context.app_key.clone()),
            }),
            cache_dir: context.cache_dir(&self.project_path, &self.url, &self.branch),
        }
    }

    pub fn view(&self, context: &GitContext) -> LinkView {
        let account = self.account(context);
        LinkView {
            provider: self.provider,
            repo_url: self.url.text.clone(),
            branch: self.branch.clone(),
            folder: self.folder.clone(),
            username: self.username.clone(),
            has_token: account.is_some() || self.token.is_some(),
            can_push: self.provider == Provider::Ssh || account.is_some() || self.token.is_some(),
            account_username: account.map(|account| account.username.clone()),
            fingerprint: self.host_key.as_deref().and_then(ssh::fingerprint),
            use_app_key: self.use_app_key,
            excluded_paths: self.excluded_paths.clone(),
            base_commit: self.base_commit.clone(),
            last_synced_at: self.last_synced_at.clone(),
        }
    }
}

impl Store {
    pub fn git_link(&self, project_path: &str) -> Result<Option<GitLink>, String> {
        let row = self.with(|connection| {
            connection
                .query_row(
                    &format!("SELECT {LINK_COLUMNS} FROM git_links WHERE project_path = ?1"),
                    params![project_path],
                    read_link_row,
                )
                .optional()
        })?;
        row.map(LinkRow::into_link).transpose()
    }

    pub fn git_linked_paths(&self) -> Result<Vec<String>, String> {
        self.with(|connection| {
            let mut statement = connection.prepare("SELECT project_path FROM git_links")?;
            let paths = statement.query_map([], |row| row.get(0))?.collect::<rusqlite::Result<Vec<String>>>();
            paths
        })
    }

    pub fn save_git_link(&self, link: &GitLink) -> Result<(), String> {
        self.with(|connection| {
            connection.execute(
                &format!(
                    "INSERT INTO git_links ({LINK_COLUMNS}) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13) \
                     ON CONFLICT(project_path) DO UPDATE SET repo_url = excluded.repo_url, branch = excluded.branch, \
                     folder = excluded.folder, token = excluded.token, uses_account = excluded.uses_account, \
                     excluded_paths = excluded.excluded_paths, base_commit = excluded.base_commit, last_synced_at = excluded.last_synced_at, \
                     provider = excluded.provider, username = excluded.username, host_key = excluded.host_key, use_app_key = excluded.use_app_key"
                ),
                params![
                    link.project_path,
                    link.url.text,
                    link.branch,
                    link.folder,
                    link.token,
                    link.uses_account,
                    link.excluded_paths.join("\n"),
                    link.base_commit,
                    link.last_synced_at,
                    link.provider.as_str(),
                    link.username,
                    link.host_key,
                    link.use_app_key,
                ],
            )
        })?;
        Ok(())
    }

    pub fn delete_git_link(&self, project_path: &str) -> Result<(), String> {
        self.with(|connection| {
            connection.execute("DELETE FROM git_link_files WHERE project_path = ?1", params![project_path])?;
            connection.execute("DELETE FROM git_links WHERE project_path = ?1", params![project_path])
        })?;
        Ok(())
    }

    pub fn git_snapshot(&self, project_path: &str) -> Result<Snapshot, String> {
        self.with(|connection| {
            let mut statement =
                connection.prepare("SELECT path, blob_sha, content_hash FROM git_link_files WHERE project_path = ?1")?;
            let rows = statement
                .query_map(params![project_path], |row| {
                    Ok((row.get::<_, String>(0)?, SnapshotEntry { blob_sha: row.get(1)?, content_hash: row.get(2)? }))
                })?
                .collect::<rusqlite::Result<Snapshot>>();
            rows
        })
    }

    pub fn apply_git_snapshot(
        &self,
        project_path: &str,
        update: &SnapshotUpdate,
        base_commit: &str,
        synced_at: &str,
    ) -> Result<(), String> {
        self.with(|connection| {
            let transaction = connection.unchecked_transaction()?;
            for path in update.removed.iter().chain(update.saved.iter().map(|(path, _)| path)) {
                transaction.execute(
                    "DELETE FROM git_link_files WHERE project_path = ?1 AND path = ?2",
                    params![project_path, path],
                )?;
            }
            for (path, entry) in &update.saved {
                transaction.execute(
                    "INSERT INTO git_link_files (project_path, path, blob_sha, content_hash) VALUES (?1, ?2, ?3, ?4)",
                    params![project_path, path, entry.blob_sha, entry.content_hash],
                )?;
            }
            transaction.execute(
                "UPDATE git_links SET base_commit = ?1, last_synced_at = ?2 WHERE project_path = ?3",
                params![base_commit, synced_at, project_path],
            )?;
            transaction.commit()
        })
    }
}
