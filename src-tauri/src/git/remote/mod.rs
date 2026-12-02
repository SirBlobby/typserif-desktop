mod git_program;
mod github;
mod gitlab;
mod installed_git;
pub mod ssh;

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use super::repo_url::{is_clean_path, RepoUrl};

const API_DOWNLOAD_THREADS: usize = 6;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Provider {
    Github,
    Gitlab,
    Generic,
    Ssh,
}

impl Provider {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Github => "github",
            Self::Gitlab => "gitlab",
            Self::Generic => "generic",
            Self::Ssh => "ssh",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        [Self::Github, Self::Gitlab, Self::Generic, Self::Ssh]
            .into_iter()
            .find(|provider| provider.as_str() == value)
    }

    pub fn detect(url: &RepoUrl) -> Self {
        if url.is_ssh() {
            return Self::Ssh;
        }
        match url.authority.trim_start_matches("www.") {
            "github.com" => Self::Github,
            "gitlab.com" => Self::Gitlab,
            _ => Self::Generic,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Github => github::SERVICE,
            Self::Gitlab => gitlab::SERVICE,
            Self::Generic | Self::Ssh => "The Git server",
        }
    }

    pub fn uses_git_program(self) -> bool {
        matches!(self, Self::Generic | Self::Ssh)
    }

    pub fn check_address(self, url: &RepoUrl) -> Result<(), String> {
        match (self, url.is_ssh()) {
            (Self::Ssh, false) => Err("Use the SSH address of the repository, like git@example.com:owner/repository.git".to_string()),
            (Self::Github | Self::Gitlab | Self::Generic, true) => Err("Pick SSH as the server type for SSH addresses".to_string()),
            (Self::Github | Self::Gitlab, false) if !url.path.contains('/') => {
                Err("The address needs the owner and repository name, like https://github.com/owner/repository".to_string())
            }
            _ => Ok(()),
        }
    }
}

#[derive(Clone)]
pub struct SshAccess {
    pub host_key: String,
    pub app_key: Option<PathBuf>,
}

#[derive(Clone)]
pub struct RemoteRepo {
    pub provider: Provider,
    pub url: RepoUrl,
    pub branch: String,
    pub folder: String,
    pub username: Option<String>,
    pub token: Option<String>,
    pub ssh: Option<SshAccess>,
    pub cache_dir: PathBuf,
}

#[derive(Debug, Clone, Serialize)]
pub struct RemoteEntry {
    pub path: String,
    pub sha: String,
    pub size: Option<u64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChangeKind {
    Added,
    Modified,
    Deleted,
}

impl ChangeKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Added => "added",
            Self::Modified => "modified",
            Self::Deleted => "deleted",
        }
    }
}

pub struct FileChange {
    pub path: String,
    pub kind: ChangeKind,
    pub content: Vec<u8>,
}

impl RemoteRepo {
    pub fn can_push(&self) -> bool {
        self.provider == Provider::Ssh || self.token.is_some()
    }

    pub fn download_threads(&self) -> usize {
        if self.provider.uses_git_program() {
            1
        } else {
            API_DOWNLOAD_THREADS
        }
    }

    fn full_path(&self, path: &str) -> String {
        if self.folder.is_empty() {
            path.to_string()
        } else {
            format!("{}/{path}", self.folder)
        }
    }

    fn relative_path(&self, full_path: &str) -> Option<String> {
        if self.folder.is_empty() {
            return Some(full_path.to_string());
        }
        full_path.strip_prefix(&format!("{}/", self.folder)).map(str::to_string)
    }
}

fn is_object_id(value: &str) -> bool {
    matches!(value.len(), 40 | 64) && value.chars().all(|character| character.is_ascii_hexdigit())
}

fn checked_object_id(provider: Provider, value: String) -> Result<String, String> {
    if is_object_id(&value) {
        Ok(value.to_ascii_lowercase())
    } else {
        Err(format!("{} sent an unexpected commit id", provider.label()))
    }
}

fn is_safe_entry(entry: &RemoteEntry) -> bool {
    is_object_id(&entry.sha) && is_clean_path(&entry.path)
}

pub fn token_owner(provider: Provider, server: &RepoUrl, token: &str) -> Result<String, String> {
    match provider {
        Provider::Github => github::token_owner(server, token),
        Provider::Gitlab => gitlab::token_owner(server, token),
        Provider::Generic | Provider::Ssh => Err("This server type needs a user name".to_string()),
    }
}

pub fn head(repo: &RemoteRepo) -> Result<String, String> {
    let commit = match repo.provider {
        Provider::Github => github::head(repo),
        Provider::Gitlab => gitlab::head(repo),
        Provider::Generic | Provider::Ssh => installed_git::head(repo),
    }?;
    checked_object_id(repo.provider, commit)
}

pub fn list_files(repo: &RemoteRepo, commit: &str) -> Result<Vec<RemoteEntry>, String> {
    let entries = match repo.provider {
        Provider::Github => github::list_files(repo, commit),
        Provider::Gitlab => gitlab::list_files(repo, commit),
        Provider::Generic | Provider::Ssh => installed_git::list_files(repo, commit),
    }?;
    Ok(entries.into_iter().filter(is_safe_entry).collect())
}

pub fn prefetch(repo: &RemoteRepo, entries: &[RemoteEntry]) {
    if repo.provider.uses_git_program() {
        let _ = installed_git::prefetch(repo, entries);
    }
}

pub fn read_blob(repo: &RemoteRepo, sha: &str) -> Result<Option<Vec<u8>>, String> {
    match repo.provider {
        Provider::Github => github::read_blob(repo, sha),
        Provider::Gitlab => gitlab::read_blob(repo, sha),
        Provider::Generic | Provider::Ssh => installed_git::read_blob(repo, sha),
    }
}

pub fn commit(repo: &RemoteRepo, base_commit: &str, changes: &[FileChange], message: &str) -> Result<String, String> {
    let commit = match repo.provider {
        Provider::Github => github::commit(repo, base_commit, changes, message),
        Provider::Gitlab => gitlab::commit(repo, changes, message),
        Provider::Generic | Provider::Ssh => installed_git::commit(repo, base_commit, changes, message),
    }?;
    checked_object_id(repo.provider, commit)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_and_checks_server_types() {
        let url = |text: &str| RepoUrl::parse_any(text).unwrap();
        assert_eq!(Provider::detect(&url("https://github.com/a/b")), Provider::Github);
        assert_eq!(Provider::detect(&url("https://gitlab.com/a/b/c")), Provider::Gitlab);
        assert_eq!(Provider::detect(&url("https://codeberg.org/a/b")), Provider::Generic);
        assert_eq!(Provider::detect(&url("git@github.com:a/b")), Provider::Ssh);
        assert!(Provider::Github.check_address(&url("git@github.com:a/b")).is_err());
        assert!(Provider::Ssh.check_address(&url("https://github.com/a/b")).is_err());
        assert!(Provider::Github.check_address(&url("https://github.com/a")).is_err());
        assert!(Provider::Generic.check_address(&url("https://git.example.com/a.git")).is_ok());
    }

    #[test]
    fn unsafe_remote_entries_are_refused() {
        let sha = "a".repeat(40);
        let entry = |path: &str, sha: &str| RemoteEntry { path: path.to_string(), sha: sha.to_string(), size: None };
        assert!(is_safe_entry(&entry("chapters/intro.typ", &sha)));
        assert!(!is_safe_entry(&entry("../escape.typ", &sha)));
        assert!(!is_safe_entry(&entry("main.typ", "not-a-sha")));
    }
}
