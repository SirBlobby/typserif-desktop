use serde_json::{json, Value};
use tauri::{AppHandle, State};

use crate::cloud::library::{checked_id, describe, request, SERVER_TOO_OLD};
use crate::db::Store;

const ROLES: [&str; 3] = ["viewer", "suggester", "editor"];
const NOT_SHARED_STATUS: u16 = 404;

fn collaborators_path(kind: &str, id: &str) -> Result<String, String> {
    let collection = match kind {
        "document" => "documents",
        "project" => "projects",
        "folder" => "folders",
        _ => return Err("This item cannot be shared".to_string()),
    };
    Ok(format!("/{collection}/{}/collaborators", checked_id(id)?))
}

fn link_path(kind: &str, id: &str) -> Result<String, String> {
    if !matches!(kind, "document" | "project") {
        return Err("Links can only be made for documents and projects".to_string());
    }
    Ok(format!("/share-links/{kind}/{}", checked_id(id)?))
}

fn read(response: ureq::Response) -> Result<Value, String> {
    response.into_json().map_err(|_| SERVER_TOO_OLD.to_string())
}

#[tauri::command(async)]
pub fn cloud_share_info(app: AppHandle, store: State<'_, Store>, kind: String, id: String) -> Result<Value, String> {
    collaborators_path(&kind, &id)?;
    read(request(&app, &store, "GET", &format!("/share-info/{kind}/{id}"))?.call().map_err(describe)?)
}

#[tauri::command(async)]
pub fn cloud_collaborators(app: AppHandle, store: State<'_, Store>, kind: String, id: String) -> Result<Value, String> {
    read(request(&app, &store, "GET", &collaborators_path(&kind, &id)?)?.call().map_err(describe)?)
}

#[tauri::command(async)]
pub fn cloud_invite(app: AppHandle, store: State<'_, Store>, kind: String, id: String, email: String, role: String) -> Result<Value, String> {
    if !ROLES.contains(&role.as_str()) {
        return Err("Unknown role".to_string());
    }
    let invite = json!({ "email": email.trim(), "role": role });
    read(request(&app, &store, "POST", &collaborators_path(&kind, &id)?)?.send_json(invite).map_err(describe)?)
}

#[tauri::command(async)]
pub fn cloud_remove_collaborator(app: AppHandle, store: State<'_, Store>, kind: String, id: String, collaborator_id: String) -> Result<(), String> {
    let path = format!("{}/{}", collaborators_path(&kind, &id)?, checked_id(&collaborator_id)?);
    request(&app, &store, "DELETE", &path)?.call().map(|_| ()).map_err(describe)
}

#[tauri::command(async)]
pub fn cloud_link_status(app: AppHandle, store: State<'_, Store>, kind: String, id: String) -> Result<Option<Value>, String> {
    match request(&app, &store, "GET", &link_path(&kind, &id)?)?.call() {
        Ok(response) => read(response).map(Some),
        Err(ureq::Error::Status(NOT_SHARED_STATUS, response)) => match response.into_string() {
            Ok(message) if message.contains("not shared by link") => Ok(None),
            Ok(message) if !message.is_empty() => Err(message),
            _ => Err(SERVER_TOO_OLD.to_string()),
        },
        Err(error) => Err(describe(error)),
    }
}

#[tauri::command(async)]
pub fn cloud_save_link(app: AppHandle, store: State<'_, Store>, kind: String, id: String, settings: Value) -> Result<Value, String> {
    read(request(&app, &store, "PUT", &link_path(&kind, &id)?)?.send_json(settings).map_err(describe)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folders_have_people_but_no_links() {
        assert_eq!(collaborators_path("folder", "a1").as_deref(), Ok("/folders/a1/collaborators"));
        assert!(link_path("folder", "a1").is_err());
        assert!(collaborators_path("trash", "a1").is_err());
        assert!(link_path("document", "../a1").is_err());
    }
}
