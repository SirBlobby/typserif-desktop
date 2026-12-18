use std::io::Read;

use base64::{engine::general_purpose::STANDARD as BASE64, Engine as _};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, State};
use typst::syntax::package::{PackageManifest, PackageSpec};

use super::files::{read_template, TemplateFile};
use crate::cloud::library::{describe, request, SERVER_TOO_OLD};
use crate::db::Store;
use crate::packages::server as server_packages;

const MAX_THUMBNAIL_BYTES: u64 = 8 * 1024 * 1024;
const REPLACED_NAMESPACES: [&str; 3] = ["preview", "local", "typstdrive"];

#[derive(Serialize, Deserialize)]
pub struct ServerTemplate {
    pub namespace: String,
    pub name: String,
    pub version: String,
    pub description: String,
    pub authors: Vec<String>,
    pub categories: Vec<String>,
    pub disciplines: Vec<String>,
    pub keywords: Vec<String>,
    pub has_thumbnail: bool,
    pub updated_at: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
}

pub fn package_spec(namespace: &str, name: &str, version: &str) -> Result<PackageSpec, String> {
    format!("@{namespace}/{name}:{version}").parse().map_err(|_| "Invalid template name".to_string())
}

fn with_own_import(source: &str, package: &PackageSpec) -> String {
    let replacement = format!("\"{package}");
    let mut text = source.to_string();
    for namespace in REPLACED_NAMESPACES.into_iter().chain([package.namespace.as_str()]) {
        let start = format!("\"@{namespace}/{}:", package.name);
        let mut parts = text.split(start.as_str());
        let mut rewritten = parts.next().unwrap_or_default().to_string();
        for part in parts {
            rewritten.push_str(&replacement);
            rewritten.push_str(part.trim_start_matches(|character: char| character.is_ascii_digit() || character == '.'));
        }
        text = rewritten;
    }
    text
}

pub fn template_files(package: &PackageSpec) -> Result<(Vec<TemplateFile>, String), String> {
    let root = server_packages::obtain(package)?;
    let manifest_text = std::fs::read_to_string(root.path().join("typst.toml")).map_err(|error| error.to_string())?;
    let manifest: PackageManifest = toml::from_str(&manifest_text).map_err(|error| error.message().to_string())?;
    let template = manifest.template.ok_or("This package has no template")?;
    let mut files = read_template(root.path(), &template.path, &template.entrypoint)?;
    for file in files.iter_mut().filter(|file| file.path.ends_with(".typ")) {
        if let Ok(source) = std::str::from_utf8(&file.data) {
            file.data = with_own_import(source, package).into_bytes();
        }
    }
    Ok((files, template.entrypoint.to_string()))
}

#[tauri::command(async)]
pub fn list_server_templates(app: AppHandle, store: State<'_, Store>) -> Result<Vec<ServerTemplate>, String> {
    let response = request(&app, &store, "GET", "/server-templates")?.call().map_err(describe)?;
    response.into_json().map_err(|_| SERVER_TOO_OLD.to_string())
}

#[tauri::command(async)]
pub fn server_template_thumbnail(app: AppHandle, store: State<'_, Store>, namespace: String, name: String, version: String) -> Result<String, String> {
    let package = package_spec(&namespace, &name, &version)?;
    let path = format!("/server-templates/{}/{}/{}/thumbnail", package.namespace, package.name, package.version);
    let response = request(&app, &store, "GET", &path)?.call().map_err(describe)?;
    let mime_type = response.content_type().to_string();
    if !mime_type.starts_with("image/") {
        return Err("The thumbnail is not an image".to_string());
    }
    let mut bytes = Vec::new();
    response.into_reader().take(MAX_THUMBNAIL_BYTES).read_to_end(&mut bytes).map_err(|error| error.to_string())?;
    Ok(format!("data:{mime_type};base64,{}", BASE64.encode(bytes)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_templates_own_import_changes() {
        let package = package_spec("oskar", "thesis", "1.2.0").unwrap();
        let source = "#import \"@preview/thesis:0.1.0\": *\n#import \"@preview/cetz:0.3.0\"\n#import \"@preview/thesis-tools:0.1.0\"";
        assert_eq!(
            with_own_import(source, &package),
            "#import \"@oskar/thesis:1.2.0\": *\n#import \"@preview/cetz:0.3.0\"\n#import \"@preview/thesis-tools:0.1.0\""
        );
    }
}
