use serde::{Deserialize, Serialize};

use super::http::{agent, describe, endpoint};

#[derive(Deserialize, Serialize, Clone)]
pub struct CloudFolder {
    pub id: String,
    pub name: String,
    pub parent_id: Option<String>,
    #[serde(default)]
    pub color: Option<String>,
}

pub fn list_folders(server_url: &str, token: &str) -> Result<Vec<CloudFolder>, String> {
    agent()
        .get(&endpoint(server_url, "/folders"))
        .set("Authorization", &format!("Bearer {}", token))
        .call()
        .map_err(describe)?
        .into_json::<Vec<CloudFolder>>()
        .map_err(|e| e.to_string())
}

pub fn create_folder(
    server_url: &str,
    token: &str,
    name: &str,
    parent_id: Option<&str>,
) -> Result<CloudFolder, String> {
    agent()
        .post(&endpoint(server_url, "/folders"))
        .set("Authorization", &format!("Bearer {}", token))
        .send_json(ureq::json!({
            "name": name,
            "parent_id": parent_id,
        }))
        .map_err(describe)?
        .into_json::<CloudFolder>()
        .map_err(|e| e.to_string())
}

pub fn rename_folder(
    server_url: &str,
    token: &str,
    folder_id: &str,
    name: &str,
) -> Result<CloudFolder, String> {
    agent()
        .patch(&endpoint(server_url, &format!("/folders/{}", folder_id)))
        .set("Authorization", &format!("Bearer {}", token))
        .send_json(ureq::json!({ "name": name }))
        .map_err(describe)?
        .into_json::<CloudFolder>()
        .map_err(|e| e.to_string())
}

pub fn move_folder(
    server_url: &str,
    token: &str,
    folder_id: &str,
    parent_id: Option<&str>,
) -> Result<CloudFolder, String> {
    agent()
        .patch(&endpoint(
            server_url,
            &format!("/folders/{}/move", folder_id),
        ))
        .set("Authorization", &format!("Bearer {}", token))
        .send_json(ureq::json!({ "parent_id": parent_id }))
        .map_err(describe)?
        .into_json::<CloudFolder>()
        .map_err(|e| e.to_string())
}

#[derive(Deserialize)]
struct FolderColorResponse {
    color: Option<String>,
}

pub fn set_folder_color(
    server_url: &str,
    token: &str,
    folder_id: &str,
    color: Option<&str>,
) -> Result<Option<String>, String> {
    agent()
        .patch(&endpoint(server_url, &format!("/folders/{}/color", folder_id)))
        .set("Authorization", &format!("Bearer {}", token))
        .send_json(ureq::json!({ "color": color }))
        .map_err(describe)?
        .into_json::<FolderColorResponse>()
        .map(|response| response.color)
        .map_err(|e| e.to_string())
}

pub fn delete_folder(server_url: &str, token: &str, folder_id: &str) -> Result<(), String> {
    agent()
        .delete(&endpoint(server_url, &format!("/folders/{}", folder_id)))
        .set("Authorization", &format!("Bearer {}", token))
        .call()
        .map_err(describe)?;
    Ok(())
}
