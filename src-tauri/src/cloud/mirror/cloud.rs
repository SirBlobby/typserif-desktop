use serde::Deserialize;
use serde_json::{json, Value};

use super::records::Kind;
use crate::cloud::sync::{self, CloudFolder};
use crate::drive::drawing_images::{embedded_images, with_images, without_images};
use base64::{engine::general_purpose::STANDARD as BASE64, Engine as _};

#[derive(Clone)]
pub struct CloudItem {
    pub kind: Kind,
    pub id: String,
    pub name: String,
    pub folder_id: Option<String>,
    pub updated_at: String,
}

pub struct Snapshot {
    pub folders: Vec<CloudFolder>,
    pub items: Vec<CloudItem>,
}

impl Snapshot {
    pub fn find(&self, kind: Kind, id: &str) -> Option<&CloudItem> {
        self.items.iter().find(|item| item.kind == kind && item.id == id)
    }

    pub fn folder(&self, id: &str) -> Option<&CloudFolder> {
        self.folders.iter().find(|folder| folder.id == id)
    }
}

#[derive(Deserialize)]
struct DrawingSummary {
    id: String,
    title: String,
    folder_id: Option<String>,
    updated_at: String,
}

pub struct Connection<'a> {
    pub server_url: &'a str,
    pub token: &'a str,
}

impl Connection<'_> {
    fn request(&self, method: &str, path: &str, body: Option<Value>) -> Result<Value, String> {
        crate::cloud::requests::request(self.server_url, self.token, method, path, body)
    }

    fn drawings(&self, query: &str) -> Result<Vec<DrawingSummary>, String> {
        serde_json::from_value(self.request("GET", &format!("/drawings{query}"), None)?).map_err(|e| e.to_string())
    }

    pub fn owned_snapshot(&self) -> Result<Snapshot, String> {
        let folders = sync::list_folders(self.server_url, self.token)?;
        let folder_ids: Vec<Option<String>> = std::iter::once(None).chain(folders.iter().map(|folder| Some(folder.id.clone()))).collect();
        let mut items = Vec::new();
        for folder_id in &folder_ids {
            for document in sync::list_documents(self.server_url, self.token, folder_id.as_deref())? {
                if document.role == "owner" {
                    items.push(CloudItem { kind: Kind::Document, id: document.id, name: document.title, folder_id: document.folder_id, updated_at: document.updated_at });
                }
            }
            let query = folder_id.as_ref().map(|id| format!("?folder_id={id}")).unwrap_or_default();
            for drawing in self.drawings(&query).unwrap_or_default() {
                items.push(CloudItem { kind: Kind::Drawing, id: drawing.id, name: drawing.title, folder_id: drawing.folder_id, updated_at: drawing.updated_at });
            }
        }
        for project in sync::list_cloud_projects(self.server_url, self.token)? {
            if project.role == "owner" {
                items.push(CloudItem { kind: Kind::Project, id: project.id, name: project.name, folder_id: project.folder_id, updated_at: project.updated_at });
            }
        }
        Ok(Snapshot { folders, items })
    }

    pub fn shared_snapshot(&self) -> Result<Snapshot, String> {
        let shared = sync::list_shared(self.server_url, self.token)?;
        let mut items: Vec<CloudItem> = shared
            .documents
            .into_iter()
            .map(|document| CloudItem { kind: Kind::Document, id: document.id, name: document.title, folder_id: None, updated_at: document.updated_at })
            .collect();
        items.extend(
            shared
                .projects
                .into_iter()
                .map(|project| CloudItem { kind: Kind::Project, id: project.id, name: project.name, folder_id: None, updated_at: project.updated_at }),
        );
        for drawing in self.drawings("?shared=true").unwrap_or_default() {
            items.push(CloudItem { kind: Kind::Drawing, id: drawing.id, name: drawing.title, folder_id: None, updated_at: drawing.updated_at });
        }
        Ok(Snapshot { folders: Vec::new(), items })
    }

    pub fn relocate(&self, kind: Kind, id: &str, folder_id: Option<&str>, name: &str) -> Result<(), String> {
        match kind {
            Kind::Folder => {
                sync::rename_folder(self.server_url, self.token, id, name)?;
                sync::move_folder(self.server_url, self.token, id, folder_id).map(|_| ())
            }
            Kind::Project => sync::relocate_cloud_project(self.server_url, self.token, id, folder_id, name),
            Kind::Document | Kind::Drawing => sync::relocate_document(self.server_url, self.token, id, folder_id, name),
        }
    }

    pub fn delete(&self, kind: Kind, id: &str) -> Result<(), String> {
        match kind {
            Kind::Folder => sync::delete_folder(self.server_url, self.token, id),
            Kind::Project => sync::delete_cloud_project(self.server_url, self.token, id),
            Kind::Document | Kind::Drawing => sync::delete_document(self.server_url, self.token, id),
        }
    }

    pub fn drawing_scene(&self, id: &str) -> Result<String, String> {
        let scene = self.request("GET", &format!("/drawings/{id}/scene"), None)?;
        Ok(match scene {
            Value::String(text) => text,
            other => serde_json::to_string_pretty(&other).map_err(|e| e.to_string())?,
        })
    }

    pub fn drawing_file(&self, id: &str) -> Result<String, String> {
        let scene = self.drawing_scene(id)?;
        let images = self.request("GET", &format!("/drawings/{id}/export"), None).unwrap_or(Value::Null);
        let svg = images.get("svg").and_then(Value::as_str);
        let png = images.get("png").and_then(Value::as_str).and_then(|encoded| BASE64.decode(encoded).ok());
        Ok(with_images(&scene, svg, png.as_deref()))
    }

    pub fn put_drawing_scene(&self, id: &str, scene: String) -> Result<(), String> {
        let images = embedded_images(scene.as_bytes());
        self.request("PUT", &format!("/drawings/{id}/scene"), Some(json!({ "scene": without_images(&scene) })))?;
        if let Some(svg) = images.svg.and_then(|svg| String::from_utf8(svg).ok()) {
            let png = images.png.map(|png| BASE64.encode(png));
            self.request("PUT", &format!("/drawings/{id}/export"), Some(json!({ "svg": svg, "png": png })))?;
        }
        Ok(())
    }

    pub fn create_drawing(&self, title: &str, folder_id: Option<&str>) -> Result<String, String> {
        sync::create_document(self.server_url, self.token, title, "", folder_id, "drawing").map(|document| document.id)
    }
}
