use base64::{engine::general_purpose::STANDARD as BASE64, Engine as _};
use serde_json::Value;
use std::io::Read;

const REQUEST_TIMEOUT_SECS: u64 = 30;
const ALLOWED_PREFIXES: [&str; 5] = ["/documents/", "/comments/", "/suggestions/", "/project-comments/", "/project-suggestions/"];
const ACCOUNT_PATHS: [&str; 19] = [
    "/notifications", "/notifications/unread", "/notifications/read", "/snippets", "/grammar", "/mentionable/document/", "/mentionable/file/",
    "/tags", "/tags/", "/recent", "/recent/", "/drawings", "/drawings/", "/references", "/references/", "/citations/lookup",
    "/fonts/policy", "/fonts/google", "/fonts/libraries/",
];
const SPACE_PATHS: [&str; 1] = ["/drawings"];
const PROJECT_PREFIX: &str = "/projects/";
const PROJECT_REVIEW_ENDINGS: [&str; 3] = ["/comments", "/suggestions", "/versions"];
const PROJECT_VERSIONS_PART: &str = "/versions/";
const PROJECT_CURRENT_FILES_ENDING: &str = "/current-files";
const PROJECT_MANIFEST_ENDING: &str = "/manifest";
const ALLOWED_METHODS: [&str; 5] = ["GET", "POST", "PUT", "PATCH", "DELETE"];
const MAX_AVATAR_BYTES: u64 = 4 * 1024 * 1024;
const MAX_FONT_BYTES: u64 = 50 * 1024 * 1024;

fn agent() -> ureq::Agent {
    ureq::AgentBuilder::new()
        .timeout(std::time::Duration::from_secs(REQUEST_TIMEOUT_SECS))
        .build()
}

fn endpoint(server_url: &str, path: &str) -> String {
    format!("{}/api/desktop{}", server_url.trim_end_matches('/'), path)
}

fn describe(error: ureq::Error) -> String {
    match error {
        ureq::Error::Status(code, response) => {
            let body = response.into_string().unwrap_or_default();
            if body.is_empty() { format!("Server returned {}", code) } else { body }
        }
        other => other.to_string(),
    }
}

fn is_project_review_path(method: &str, path: &str) -> bool {
    if !path.starts_with(PROJECT_PREFIX) {
        return false;
    }
    let is_review = PROJECT_REVIEW_ENDINGS.iter().any(|ending| path.ends_with(ending));
    let is_manifest = method == "GET" && path.ends_with(PROJECT_MANIFEST_ENDING);
    let is_version = path.contains(PROJECT_VERSIONS_PART);
    let is_current_files = method == "GET" && path.ends_with(PROJECT_CURRENT_FILES_ENDING);
    is_review || is_manifest || is_version || is_current_files
}

fn is_safe_query(query: &str) -> bool {
    query.chars().all(|character| character.is_ascii_alphanumeric() || "-_=&%.,".contains(character))
}

fn check_request(method: &str, full_path: &str) -> Result<(), String> {
    if !ALLOWED_METHODS.contains(&method) {
        return Err(format!("Unsupported method {method}"));
    }
    let (path, query) = full_path.split_once('?').unwrap_or((full_path, ""));
    if !is_safe_query(query) {
        return Err(format!("Unsupported path {full_path}"));
    }
    let account_path = ACCOUNT_PATHS.iter().any(|allowed| if allowed.ends_with('/') { path.starts_with(allowed) } else { path == *allowed });
    let known_path = account_path || ALLOWED_PREFIXES.iter().any(|prefix| path.starts_with(prefix)) || is_project_review_path(method, path);
    let allowed_path = known_path && !path.contains("..") && !path.contains('?');
    if !allowed_path {
        return Err(format!("Unsupported path {path}"));
    }
    Ok(())
}

pub fn request(server_url: &str, token: &str, method: &str, path: &str, body: Option<Value>) -> Result<Value, String> {
    check_request(method, path)?;
    let mut pending = agent()
        .request(method, &endpoint(server_url, path))
        .set("Authorization", &format!("Bearer {}", token));
    if SPACE_PATHS.iter().any(|prefix| path.starts_with(prefix)) {
        pending = crate::accounts::spaces::with_space_header(pending);
    }
    let response = match body {
        Some(json) => pending.send_json(json),
        None => pending.call(),
    }
    .map_err(describe)?;

    let text = response.into_string().map_err(|error| error.to_string())?;
    if text.trim().is_empty() {
        return Ok(Value::Null);
    }
    Ok(serde_json::from_str(&text).unwrap_or(Value::String(text)))
}

pub fn font_file(server_url: &str, token: &str, file_id: &str) -> Result<Vec<u8>, String> {
    if file_id.is_empty() || !file_id.chars().all(|character| character.is_ascii_alphanumeric() || character == '-') {
        return Err("Invalid font id".to_string());
    }
    let response = agent()
        .get(&endpoint(server_url, &format!("/fonts/files/{file_id}")))
        .set("Authorization", &format!("Bearer {}", token))
        .call()
        .map_err(describe)?;
    let mut bytes = Vec::new();
    response
        .into_reader()
        .take(MAX_FONT_BYTES)
        .read_to_end(&mut bytes)
        .map_err(|error| error.to_string())?;
    Ok(bytes)
}

pub fn user_avatar(server_url: &str, token: &str, user_id: &str) -> Result<Option<String>, String> {
    if user_id.is_empty() || !user_id.chars().all(|character| character.is_ascii_alphanumeric() || character == '-') {
        return Err("Invalid user id".to_string());
    }
    let response = match agent()
        .get(&endpoint(server_url, &format!("/users/{user_id}/avatar")))
        .set("Authorization", &format!("Bearer {}", token))
        .call()
    {
        Ok(response) => response,
        Err(ureq::Error::Status(404, _)) => return Ok(None),
        Err(error) => return Err(describe(error)),
    };

    let content_type = response.content_type().to_string();
    let mut bytes = Vec::new();
    response
        .into_reader()
        .take(MAX_AVATAR_BYTES)
        .read_to_end(&mut bytes)
        .map_err(|error| error.to_string())?;
    Ok(Some(format!("data:{};base64,{}", content_type, BASE64.encode(bytes))))
}
