use base64::{engine::general_purpose::STANDARD as BASE64, Engine as _};
use serde::{Deserialize, Serialize};

use super::http::{agent, describe, endpoint};
use crate::drive::workspace::is_text_file;

#[derive(Deserialize, Serialize, Clone)]
pub struct ProjectSummary {
    pub id: String,
    pub name: String,
    pub entrypoint: String,
    pub folder_id: Option<String>,
    pub role: String,
    pub updated_at: String,
}

pub fn list_spaces(server_url: &str, token: &str) -> Result<Vec<crate::accounts::spaces::CloudSpace>, String> {
    agent()
        .get(&endpoint(server_url, "/spaces"))
        .set("Authorization", &format!("Bearer {}", token))
        .call()
        .map_err(describe)?
        .into_json::<Vec<crate::accounts::spaces::CloudSpace>>()
        .map_err(|e| e.to_string())
}

pub fn list_cloud_projects(server_url: &str, token: &str) -> Result<Vec<ProjectSummary>, String> {
    agent()
        .get(&endpoint(server_url, "/projects"))
        .set("Authorization", &format!("Bearer {}", token))
        .call()
        .map_err(describe)?
        .into_json::<Vec<ProjectSummary>>()
        .map_err(|e| e.to_string())
}

pub fn create_cloud_project(
    server_url: &str,
    token: &str,
    name: &str,
    folder_id: Option<&str>,
    entrypoint: Option<&str>,
) -> Result<ProjectSummary, String> {
    agent()
        .post(&endpoint(server_url, "/projects"))
        .set("Authorization", &format!("Bearer {}", token))
        .send_json(ureq::json!({ "name": name, "folder_id": folder_id, "entrypoint": entrypoint }))
        .map_err(describe)?
        .into_json::<ProjectSummary>()
        .map_err(|e| e.to_string())
}

pub fn delete_cloud_project(
    server_url: &str,
    token: &str,
    cloud_project_id: &str,
) -> Result<(), String> {
    agent()
        .delete(&endpoint(server_url, &format!("/projects/{}", cloud_project_id)))
        .set("Authorization", &format!("Bearer {}", token))
        .call()
        .map_err(describe)?;
    Ok(())
}

pub fn move_cloud_project(
    server_url: &str,
    token: &str,
    cloud_project_id: &str,
    folder_id: Option<&str>,
) -> Result<ProjectSummary, String> {
    agent()
        .patch(&endpoint(server_url, &format!("/projects/{}", cloud_project_id)))
        .set("Authorization", &format!("Bearer {}", token))
        .send_json(ureq::json!({ "folder_id": folder_id }))
        .map_err(describe)?
        .into_json::<ProjectSummary>()
        .map_err(|e| e.to_string())
}

pub fn relocate_cloud_project(server_url: &str, token: &str, cloud_project_id: &str, folder_id: Option<&str>, name: &str) -> Result<(), String> {
    agent()
        .patch(&endpoint(server_url, &format!("/projects/{}", cloud_project_id)))
        .set("Authorization", &format!("Bearer {}", token))
        .send_json(ureq::json!({ "folder_id": folder_id, "name": name }))
        .map_err(describe)?;
    Ok(())
}

#[derive(Deserialize)]
pub struct ManifestEntry {
    pub id: String,
    pub path: String,
    pub hash: String,
}

#[derive(Deserialize)]
pub struct ProjectManifest {
    pub entrypoint: String,
    pub files: Vec<ManifestEntry>,
}

pub fn get_manifest(
    server_url: &str,
    token: &str,
    cloud_project_id: &str,
) -> Result<ProjectManifest, String> {
    agent()
        .get(&endpoint(
            server_url,
            &format!("/projects/{}/manifest", cloud_project_id),
        ))
        .set("Authorization", &format!("Bearer {}", token))
        .call()
        .map_err(describe)?
        .into_json::<ProjectManifest>()
        .map_err(|e| e.to_string())
}

#[derive(Deserialize)]
pub struct FileContent {
    pub kind: String,
    pub hash: String,
    pub encoding: String,
    pub content: String,
}

impl FileContent {
    pub fn bytes(&self) -> Result<Vec<u8>, String> {
        if self.encoding == "base64" {
            BASE64
                .decode(self.content.as_bytes())
                .map_err(|e| format!("Invalid base64 from server: {}", e))
        } else {
            Ok(self.content.clone().into_bytes())
        }
    }
}

pub fn pull_file(
    server_url: &str,
    token: &str,
    cloud_project_id: &str,
    path: &str,
) -> Result<FileContent, String> {
    agent()
        .get(&endpoint(
            server_url,
            &format!("/projects/{}/file", cloud_project_id),
        ))
        .query("path", path)
        .set("Authorization", &format!("Bearer {}", token))
        .call()
        .map_err(describe)?
        .into_json::<FileContent>()
        .map_err(|e| e.to_string())
}

#[derive(Deserialize)]
pub(super) struct ConflictBody {
    pub(super) server_hash: String,
    pub(super) encoding: String,
    pub(super) server_content: String,
}

pub enum PushResult {
    Applied,
    Conflict { server_hash: String, server_text: String },
}

pub fn push_file(
    server_url: &str,
    token: &str,
    cloud_project_id: &str,
    path: &str,
    bytes: &[u8],
    base_hash: Option<&str>,
) -> Result<PushResult, String> {
    let (encoding, content) = if is_text_file(path) {
        ("utf8", String::from_utf8_lossy(bytes).to_string())
    } else {
        ("base64", BASE64.encode(bytes))
    };

    let response = agent()
        .put(&endpoint(
            server_url,
            &format!("/projects/{}/file", cloud_project_id),
        ))
        .set("Authorization", &format!("Bearer {}", token))
        .send_json(ureq::json!({
            "path": path,
            "content": content,
            "encoding": encoding,
            "base_hash": base_hash,
        }));

    match response {
        Ok(_) => Ok(PushResult::Applied),
        Err(ureq::Error::Status(409, body)) => {
            let conflict = body
                .into_json::<ConflictBody>()
                .map_err(|e| format!("Malformed conflict response: {}", e))?;
            let server_text = if conflict.encoding == "base64" {
                String::new()
            } else {
                conflict.server_content
            };
            Ok(PushResult::Conflict {
                server_hash: conflict.server_hash,
                server_text,
            })
        }
        Err(other) => Err(describe(other)),
    }
}

pub fn delete_remote_file(
    server_url: &str,
    token: &str,
    cloud_project_id: &str,
    path: &str,
) -> Result<(), String> {
    let response = agent()
        .delete(&endpoint(
            server_url,
            &format!("/projects/{}/file", cloud_project_id),
        ))
        .query("path", path)
        .set("Authorization", &format!("Bearer {}", token))
        .call();

    match response {
        Ok(_) => Ok(()),
        Err(ureq::Error::Status(404, _)) => Ok(()),
        Err(other) => Err(describe(other)),
    }
}
