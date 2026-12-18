use serde::{Deserialize, Serialize};
use tauri::{AppHandle, State};

use super::authors::{fill_authors, TemplateAuthor};
use super::files::{clean_path, TemplateFile};
use super::layout::{default_kind, document_file, load_template, CreatedKind, TemplateSpec};
use crate::db::Store;
use crate::join_path;
use crate::drive::workspace::{self, ProjectMeta};

const MAX_TITLE_LENGTH: usize = 200;
const MAX_AUTHORS: usize = 50;

#[derive(Deserialize)]
pub struct TemplateRequest {
    pub namespace: Option<String>,
    pub name: String,
    pub version: String,
    pub title: String,
    pub parent: String,
    #[serde(default)]
    pub authors: Vec<TemplateAuthor>,
    #[serde(default)]
    pub kind: Option<CreatedKind>,
}

#[derive(Serialize)]
pub struct CreatedEntry {
    pub kind: &'static str,
    pub path: String,
    pub authors_filled: Option<bool>,
}

fn clean_title(title: &str) -> Result<String, String> {
    let title: String = title.trim().chars().take(MAX_TITLE_LENGTH).collect();
    if title.is_empty() {
        return Err("Give the new document a name".to_string());
    }
    if title.chars().any(|character| matches!(character, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|')) {
        return Err("Names cannot contain / \\ : * ? \" < > or |".to_string());
    }
    Ok(title)
}

fn fill_entrypoint_authors(files: &mut [TemplateFile], entrypoint: &str, authors: &[TemplateAuthor]) -> bool {
    let Some(file) = files.iter_mut().find(|file| file.path == clean_path(entrypoint)) else {
        return false;
    };
    let Ok(source) = std::str::from_utf8(&file.data) else {
        return false;
    };
    match fill_authors(source, authors) {
        Some(filled) => {
            file.data = filled.into_bytes();
            true
        }
        None => false,
    }
}

fn write_document(app: &AppHandle, store: &Store, parent: &str, title: &str, file: &TemplateFile) -> Result<String, String> {
    let path = join_path(parent, &format!("{title}.typ"));
    let full = workspace::workspace_path(app, store, &path)?;
    if full.exists() {
        return Err(format!("'{title}.typ' already exists"));
    }
    if let Some(directory) = full.parent() {
        std::fs::create_dir_all(directory).map_err(|error| error.to_string())?;
    }
    std::fs::write(&full, &file.data).map_err(|error| error.to_string())?;
    Ok(path)
}

fn write_project(
    app: &AppHandle,
    store: &Store,
    parent: &str,
    title: &str,
    entrypoint: &str,
    files: &[TemplateFile],
) -> Result<String, String> {
    let path = join_path(parent, title);
    let full = workspace::workspace_path(app, store, &path)?;
    if full.exists() {
        return Err(format!("'{title}' already exists"));
    }
    std::fs::create_dir_all(&full).map_err(|error| error.to_string())?;

    for file in files {
        let destination = workspace::project_file_path(&full, &file.path)?;
        if let Some(directory) = destination.parent() {
            std::fs::create_dir_all(directory).map_err(|error| error.to_string())?;
        }
        std::fs::write(&destination, &file.data).map_err(|error| error.to_string())?;
    }

    workspace::ensure_project_marker(&full)?;
    store.save_meta(
        &path,
        &ProjectMeta {
            entrypoint: clean_path(entrypoint).to_string(),
            ..Default::default()
        },
    )?;
    Ok(path)
}

#[tauri::command(async)]
pub fn create_from_template(app: AppHandle, store: State<'_, Store>, request: TemplateRequest) -> Result<CreatedEntry, String> {
    let title = clean_title(&request.title)?;
    let spec = TemplateSpec { namespace: request.namespace.clone(), name: request.name.clone(), version: request.version.clone() };
    let (mut files, entrypoint) = load_template(&spec)?;
    let kind = request.kind.unwrap_or_else(|| default_kind(&files, &entrypoint));
    if kind == CreatedKind::Document {
        let index = document_file(&files, &entrypoint).ok_or("This template has more than one Typst file, so it can only become a project")?;
        files = vec![files.swap_remove(index)];
    }

    let authors: Vec<TemplateAuthor> = request.authors.into_iter().take(MAX_AUTHORS).collect();
    let authors_filled = (!authors.is_empty()).then(|| fill_entrypoint_authors(&mut files, &entrypoint, &authors));

    if kind == CreatedKind::Document {
        let path = write_document(&app, &store, &request.parent, &title, &files[0])?;
        return Ok(CreatedEntry { kind: "document", path, authors_filled });
    }

    let path = write_project(&app, &store, &request.parent, &title, &entrypoint, &files)?;
    Ok(CreatedEntry { kind: "project", path, authors_filled })
}
