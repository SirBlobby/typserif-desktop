use serde::{Deserialize, Serialize};
use serde_json::Value;
use tauri::{AppHandle, State};

use crate::db::Store;

const REQUEST_TIMEOUT_SECS: u64 = 30;
pub const SERVER_TOO_OLD: &str = "Update your Typserif server to use this";

#[derive(Serialize, Deserialize)]
pub struct StarredDocument {
    pub id: String,
    pub title: String,
}

#[derive(Serialize, Deserialize)]
pub struct StarredProject {
    pub id: String,
    pub name: String,
}

#[derive(Serialize, Deserialize)]
pub struct CloudStars {
    pub documents: Vec<StarredDocument>,
    pub projects: Vec<StarredProject>,
}

#[derive(Serialize, Deserialize)]
pub struct TrashEntry {
    pub id: String,
    pub kind: String,
    #[serde(default)]
    pub item_id: Option<String>,
    pub name: String,
    pub original_folder_name: Option<String>,
    pub deleted_at: String,
    pub deleted_by_name: Option<String>,
    pub expires_at: Option<String>,
}

#[derive(Serialize, Deserialize)]
pub struct TrashListing {
    pub retention_days: i64,
    pub items: Vec<TrashEntry>,
}

#[derive(Serialize, Deserialize)]
pub struct CloudTextMatch {
    pub id: String,
    pub title: String,
    pub shared: bool,
    pub match_count: usize,
    pub snippet: String,
}

#[derive(Serialize, Deserialize)]
pub struct CloudStorage {
    #[serde(default)]
    pub documents_size_bytes: i64,
    #[serde(default)]
    pub files_size_bytes: i64,
    #[serde(default)]
    pub projects_size_bytes: i64,
    #[serde(default)]
    pub fonts_size_bytes: i64,
    #[serde(default)]
    pub trash_size_bytes: i64,
    pub total_size_bytes: i64,
    pub quota_bytes: i64,
}

fn is_safe_id(id: &str) -> bool {
    !id.is_empty() && id.chars().all(|character| character.is_ascii_alphanumeric() || character == '-')
}

pub fn checked_id(id: &str) -> Result<&str, String> {
    if is_safe_id(id) {
        Ok(id)
    } else {
        Err("Invalid item id".to_string())
    }
}

pub fn describe(error: ureq::Error) -> String {
    match error {
        ureq::Error::Status(code, response) => {
            let body = response.into_string().unwrap_or_default();
            match (code, body.is_empty()) {
                (404 | 405, true) => SERVER_TOO_OLD.to_string(),
                (_, true) => format!("Server returned {code}"),
                _ => body,
            }
        }
        other => other.to_string(),
    }
}

fn send(app: &AppHandle, store: &State<'_, Store>, method: &str, path: &str) -> Result<ureq::Response, String> {
    request(app, store, method, path)?.call().map_err(describe)
}

pub fn request(app: &AppHandle, store: &State<'_, Store>, method: &str, path: &str) -> Result<ureq::Request, String> {
    let (server_url, token) = crate::cloud::credentials(app, store)?;
    let request = ureq::AgentBuilder::new()
        .timeout(std::time::Duration::from_secs(REQUEST_TIMEOUT_SECS))
        .middleware(crate::accounts::spaces::add_space_header)
        .build()
        .request(method, &format!("{}/api/desktop{path}", server_url.trim_end_matches('/')))
        .set("Authorization", &format!("Bearer {token}"));
    Ok(request)
}

#[tauri::command(async)]
pub fn cloud_stars(app: AppHandle, store: State<'_, Store>) -> Result<CloudStars, String> {
    send(&app, &store, "GET", "/stars")?.into_json().map_err(|_| SERVER_TOO_OLD.to_string())
}

#[tauri::command(async)]
pub fn cloud_set_star(app: AppHandle, store: State<'_, Store>, kind: String, id: String, starred: bool) -> Result<(), String> {
    if !matches!(kind.as_str(), "document" | "project") {
        return Err("Only documents and projects can be starred".to_string());
    }
    let method = if starred { "PUT" } else { "DELETE" };
    send(&app, &store, method, &format!("/stars/{kind}/{}", checked_id(&id)?)).map(|_| ())
}

#[tauri::command(async)]
pub fn cloud_trash(app: AppHandle, store: State<'_, Store>) -> Result<TrashListing, String> {
    send(&app, &store, "GET", "/trash")?.into_json().map_err(|_| SERVER_TOO_OLD.to_string())
}

#[tauri::command(async)]
pub fn cloud_restore_trash_entry(app: AppHandle, store: State<'_, Store>, id: String) -> Result<(), String> {
    send(&app, &store, "POST", &format!("/trash/{}/restore", checked_id(&id)?)).map(|_| ())
}

#[tauri::command(async)]
pub fn cloud_delete_trash_entry(app: AppHandle, store: State<'_, Store>, id: String) -> Result<(), String> {
    send(&app, &store, "DELETE", &format!("/trash/{}", checked_id(&id)?)).map(|_| ())
}

#[tauri::command(async)]
pub fn cloud_empty_trash(app: AppHandle, store: State<'_, Store>) -> Result<Value, String> {
    send(&app, &store, "DELETE", "/trash")?.into_json().map_err(|error| error.to_string())
}

#[tauri::command(async)]
pub fn cloud_search_text(app: AppHandle, store: State<'_, Store>, query: String, shared_only: bool) -> Result<Vec<CloudTextMatch>, String> {
    let mut search = request(&app, &store, "GET", "/search")?.query("q", &query);
    if shared_only {
        search = search.query("shared", "true");
    }
    search.call().map_err(describe)?.into_json().map_err(|_| SERVER_TOO_OLD.to_string())
}

#[tauri::command(async)]
pub fn cloud_storage(app: AppHandle, store: State<'_, Store>) -> Result<CloudStorage, String> {
    send(&app, &store, "GET", "/storage")?.into_json().map_err(|_| SERVER_TOO_OLD.to_string())
}

#[tauri::command(async)]
pub fn cloud_themes(app: AppHandle, store: State<'_, Store>) -> Result<Value, String> {
    send(&app, &store, "GET", "/themes")?.into_json().map_err(|_| SERVER_TOO_OLD.to_string())
}

#[cfg(test)]
mod tests {
    use super::is_safe_id;

    #[test]
    fn ids_cannot_change_the_request_path() {
        assert!(is_safe_id("3f2a-91bc"));
        for id in ["", "../trash", "a/b", "a?b", "a%2Fb"] {
            assert!(!is_safe_id(id));
        }
    }
}
