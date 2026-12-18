use serde::{Deserialize, Serialize};

use super::files::{clean_path, TemplateFile};
use super::{index, server};

#[derive(Deserialize, Clone, Copy, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum CreatedKind {
    Document,
    Project,
}

impl CreatedKind {
    pub fn as_str(self) -> &'static str {
        match self {
            CreatedKind::Document => "document",
            CreatedKind::Project => "project",
        }
    }
}

#[derive(Deserialize)]
pub struct TemplateSpec {
    pub namespace: Option<String>,
    pub name: String,
    pub version: String,
}

#[derive(Serialize)]
pub struct TemplateLayout {
    files: usize,
    can_be_document: bool,
    default_kind: &'static str,
}

pub fn load_template(spec: &TemplateSpec) -> Result<(Vec<TemplateFile>, String), String> {
    if let Some(namespace) = &spec.namespace {
        return server::template_files(&server::package_spec(namespace, &spec.name, &spec.version)?);
    }
    let template = index::find(&spec.name, &spec.version)?;
    Ok((super::files::template_files(&template)?, template.entrypoint))
}

pub fn document_file(files: &[TemplateFile], entrypoint: &str) -> Option<usize> {
    let entrypoint = clean_path(entrypoint);
    let typst_files = files.iter().filter(|file| file.path.ends_with(".typ")).count();
    if !entrypoint.ends_with(".typ") || typst_files != 1 {
        return None;
    }
    files.iter().position(|file| file.path == entrypoint)
}

pub fn default_kind(files: &[TemplateFile], entrypoint: &str) -> CreatedKind {
    if files.len() == 1 && document_file(files, entrypoint).is_some() {
        CreatedKind::Document
    } else {
        CreatedKind::Project
    }
}

#[tauri::command(async)]
pub fn template_layout(spec: TemplateSpec) -> Result<TemplateLayout, String> {
    let (files, entrypoint) = load_template(&spec)?;
    Ok(TemplateLayout {
        files: files.len(),
        can_be_document: document_file(&files, &entrypoint).is_some(),
        default_kind: default_kind(&files, &entrypoint).as_str(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(path: &str) -> TemplateFile {
        TemplateFile { path: path.to_string(), data: Vec::new() }
    }

    #[test]
    fn one_typst_file_can_become_a_document() {
        let files = vec![file("main.typ"), file("logo.png")];
        assert_eq!(document_file(&files, "main.typ"), Some(0));
        assert!(default_kind(&files, "main.typ") == CreatedKind::Project);
        assert!(default_kind(&files[..1], "main.typ") == CreatedKind::Document);
        assert_eq!(document_file(&[file("main.typ"), file("chapter.typ")], "main.typ"), None);
    }
}
