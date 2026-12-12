use std::collections::HashMap;
use std::io::{BufReader, Read};
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use base64::{engine::general_purpose::STANDARD as BASE64, Engine as _};
use serde::{Deserialize, Serialize};
use serde_json::json;
use tauri::{AppHandle, Manager, State};
use typst::diag::PackageError;
use typst::syntax::package::PackageSpec;
use typst_kit::files::FsRoot;
use typst_kit::packages::FsPackages;

use crate::cloud::library::{describe, request, SERVER_TOO_OLD};
use crate::db::Store;
use crate::drive::workspace::{content_hash, project_file_path};

const OTHER_NAMESPACES: [&str; 2] = ["preview", "local"];
const FOLDER: &str = "server-packages";
const RETRY_AFTER: Duration = Duration::from_secs(60);
const MAX_DOWNLOAD_BYTES: u64 = 400 * 1024 * 1024;

static APP: OnceLock<AppHandle> = OnceLock::new();
static FAILURES: Mutex<Option<HashMap<String, (Instant, String)>>> = Mutex::new(None);

#[derive(Deserialize)]
struct PackageFile {
    path: String,
    data_base64: String,
}

#[derive(Serialize, Deserialize)]
pub struct ServerPackage {
    pub id: String,
    pub namespace: String,
    pub name: String,
    pub description: Option<String>,
    pub visibility: String,
    pub owner_name: Option<String>,
    pub latest_version: Option<String>,
}

pub fn connect(app: &AppHandle) {
    let _ = APP.set(app.clone());
}

pub fn is_server_package(spec: &PackageSpec) -> bool {
    !OTHER_NAMESPACES.contains(&spec.namespace.as_str())
}

fn packages_folder(app: &AppHandle) -> Result<PathBuf, String> {
    Ok(app.path().app_data_dir().map_err(|error| error.to_string())?.join(FOLDER))
}

fn server_folder(app: &AppHandle, server_url: &str) -> Result<PathBuf, String> {
    let server = content_hash(server_url.trim_end_matches('/').as_bytes());
    Ok(packages_folder(app)?.join(&server[..16]))
}

fn download(app: &AppHandle, spec: &PackageSpec) -> Result<Vec<(String, Vec<u8>)>, String> {
    let store = app.state::<Store>();
    let path = format!("/package-files/{}/{}/{}", spec.namespace, spec.name, spec.version);
    let response = request(app, &store, "GET", &path)?.call().map_err(describe)?;
    let files: Vec<PackageFile> =
        serde_json::from_reader(BufReader::new(response.into_reader().take(MAX_DOWNLOAD_BYTES))).map_err(|_| SERVER_TOO_OLD.to_string())?;
    files
        .into_iter()
        .map(|file| BASE64.decode(file.data_base64).map(|data| (file.path, data)).map_err(|error| error.to_string()))
        .collect()
}

fn store_package(packages: &FsPackages, spec: &PackageSpec, files: &[(String, Vec<u8>)]) -> Result<(), String> {
    packages
        .store(spec, |folder| {
            for (path, data) in files {
                write_file(folder, path, data).map_err(|error| PackageError::Other(Some(error.into())))?;
            }
            Ok(())
        })
        .map_err(|error| error.to_string())
}

fn write_file(folder: &std::path::Path, path: &str, data: &[u8]) -> Result<(), String> {
    let destination = project_file_path(folder, path)?;
    if let Some(parent) = destination.parent() {
        std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    std::fs::write(destination, data).map_err(|error| error.to_string())
}

pub fn obtain(spec: &PackageSpec) -> Result<FsRoot, String> {
    let app = APP.get().ok_or("The app is still starting")?;
    let settings = crate::drive::workspace::load_settings(app, &app.state::<Store>())?;
    if settings.device_token.is_none() {
        return Err(format!("Sign in to Typserif to use {spec}"));
    }
    let packages = FsPackages::new(server_folder(app, &settings.server_url)?);
    if let Some(root) = packages.obtain(spec) {
        return Ok(root);
    }

    let mut failures = FAILURES.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let failures = failures.get_or_insert_with(HashMap::new);
    let key = format!("{}{spec}", settings.server_url);
    if let Some((failed_at, message)) = failures.get(&key) {
        if failed_at.elapsed() < RETRY_AFTER {
            return Err(message.clone());
        }
    }
    if let Some(root) = packages.obtain(spec) {
        return Ok(root);
    }
    match download(app, spec).and_then(|files| store_package(&packages, spec, &files)) {
        Ok(()) => {
            failures.remove(&key);
            packages.obtain(spec).ok_or_else(|| format!("{spec} could not be stored"))
        }
        Err(error) => {
            let message = format!("Could not download {spec}: {error}");
            failures.insert(key, (Instant::now(), message.clone()));
            Err(message)
        }
    }
}

pub fn forget_downloads(app: &AppHandle) {
    if let Ok(folder) = packages_folder(app) {
        let _ = std::fs::remove_dir_all(folder);
    }
}

#[tauri::command(async)]
pub fn list_server_packages(app: AppHandle, store: State<'_, Store>) -> Result<Vec<ServerPackage>, String> {
    let response = request(&app, &store, "GET", "/packages")?.call().map_err(describe)?;
    response.into_json().map_err(|_| SERVER_TOO_OLD.to_string())
}

#[tauri::command(async)]
pub fn publish_server_package(app: AppHandle, store: State<'_, Store>, project_id: String) -> Result<ServerPackage, String> {
    let response = request(&app, &store, "POST", "/packages/publish")?
        .send_json(json!({ "project_id": project_id, "version": null, "visibility": "private" }))
        .map_err(describe)?;
    response.into_json().map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_other_namespaces_come_from_the_server() {
        assert!(is_server_package(&"@oskar/thesis:1.0.0".parse().unwrap()));
        assert!(!is_server_package(&"@preview/cetz:0.3.0".parse().unwrap()));
        assert!(!is_server_package(&"@local/notes:0.1.0".parse().unwrap()));
    }
}
