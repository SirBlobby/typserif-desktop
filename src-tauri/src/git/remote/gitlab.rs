use base64::{engine::general_purpose::STANDARD as BASE64, Engine as _};
use serde_json::{json, Value};

use super::{ChangeKind, FileChange, RemoteEntry, RemoteRepo};
use crate::git::http::{self, encode_segment, text_field, Client};
use crate::git::repo_url::RepoUrl;

pub const SERVICE: &str = "GitLab";
const PAGE_SIZE: usize = 100;
const MAX_PAGES: usize = 200;
const SYMLINK_MODE: &str = "120000";

fn unreadable() -> String {
    http::unreadable(SERVICE)
}

fn headers(token: Option<&str>) -> Vec<(&'static str, String)> {
    token.iter().map(|token| ("PRIVATE-TOKEN", token.to_string())).collect()
}

fn client(repo: &RemoteRepo) -> Client {
    let base = format!("{}/api/v4/projects/{}", repo.url.web_base(), encode_segment(&repo.url.path));
    Client::new(SERVICE, base, headers(repo.token.as_deref()))
}

pub fn token_owner(server: &RepoUrl, token: &str) -> Result<String, String> {
    let body = Client::new(SERVICE, format!("{}/api/v4", server.web_base()), headers(Some(token))).get_json("/user")?;
    text_field(&body, "/username").ok_or_else(unreadable)
}

pub fn head(repo: &RemoteRepo) -> Result<String, String> {
    let body = client(repo).get_json(&format!("/repository/branches/{}", encode_segment(&repo.branch)))?;
    text_field(&body, "/commit/id").ok_or_else(unreadable)
}

fn file_entry(repo: &RemoteRepo, entry: &Value) -> Option<RemoteEntry> {
    let is_file = text_field(entry, "/type")? == "blob" && text_field(entry, "/mode")? != SYMLINK_MODE;
    is_file.then_some(())?;
    Some(RemoteEntry {
        path: repo.relative_path(&text_field(entry, "/path")?)?,
        sha: text_field(entry, "/id")?,
        size: None,
    })
}

pub fn list_files(repo: &RemoteRepo, commit: &str) -> Result<Vec<RemoteEntry>, String> {
    let client = client(repo);
    let folder_filter = if repo.folder.is_empty() { String::new() } else { format!("&path={}", encode_segment(&repo.folder)) };
    let mut entries = Vec::new();
    let mut page = 1;
    while page <= MAX_PAGES {
        let response =
            client.get(&format!("/repository/tree?ref={commit}&recursive=true&per_page={PAGE_SIZE}&page={page}{folder_filter}"), &[])?;
        let next_page = response.header("X-Next-Page").and_then(|value| value.trim().parse::<usize>().ok());
        let listing = response.into_json::<Value>().map_err(|_| unreadable())?;
        let listed = listing.as_array().ok_or_else(unreadable)?;
        entries.extend(listed.iter().filter_map(|entry| file_entry(repo, entry)));
        match next_page {
            Some(next) if next > page => page = next,
            _ => return Ok(entries),
        }
    }
    Err("This folder has too many files to sync. Link a smaller folder.".to_string())
}

pub fn read_blob(repo: &RemoteRepo, sha: &str) -> Result<Option<Vec<u8>>, String> {
    let client = client(repo);
    let response = client.get(&format!("/repository/blobs/{sha}/raw"), &[])?;
    client.read_limited(response)
}

fn action(repo: &RemoteRepo, change: &FileChange) -> Value {
    let file_path = repo.full_path(&change.path);
    let action = match change.kind {
        ChangeKind::Deleted => return json!({ "action": "delete", "file_path": file_path }),
        ChangeKind::Added => "create",
        ChangeKind::Modified => "update",
    };
    json!({ "action": action, "file_path": file_path, "content": BASE64.encode(&change.content), "encoding": "base64" })
}

pub fn commit(repo: &RemoteRepo, changes: &[FileChange], message: &str) -> Result<String, String> {
    let actions: Vec<Value> = changes.iter().map(|change| action(repo, change)).collect();
    let body = client(repo).send_json(
        "POST",
        "/repository/commits",
        &json!({ "branch": repo.branch, "commit_message": message, "actions": actions }),
    )?;
    text_field(&body, "/id").ok_or_else(unreadable)
}
