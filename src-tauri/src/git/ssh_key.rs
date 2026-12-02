use std::path::PathBuf;

use serde::Serialize;
use tauri::{AppHandle, Manager};

use super::programs::program;
use super::remote::ssh;

const KEY_FOLDER: &str = "ssh";
const KEY_NAME: &str = "id_ed25519";
const KEY_COMMENT: &str = "Typserif Desktop";

#[derive(Serialize)]
pub struct SshKeyView {
    pub public_key: String,
    pub fingerprint: String,
}

pub fn key_path(app: &AppHandle) -> Result<PathBuf, String> {
    let directory = app.path().app_data_dir().map_err(|error| error.to_string())?;
    Ok(directory.join(KEY_FOLDER).join(KEY_NAME))
}

fn public_key_path(app: &AppHandle) -> Result<PathBuf, String> {
    Ok(key_path(app)?.with_extension("pub"))
}

fn saved_key(app: &AppHandle) -> Result<Option<SshKeyView>, String> {
    if !key_path(app)?.is_file() {
        return Ok(None);
    }
    let Ok(content) = std::fs::read_to_string(public_key_path(app)?) else {
        return Ok(None);
    };
    let public_key = content.trim().to_string();
    Ok(ssh::fingerprint(&public_key).map(|fingerprint| SshKeyView { public_key, fingerprint }))
}

#[cfg(unix)]
fn make_private(directory: &std::path::Path) -> std::io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(directory, std::fs::Permissions::from_mode(0o700))
}

#[cfg(not(unix))]
fn make_private(_directory: &std::path::Path) -> std::io::Result<()> {
    Ok(())
}

#[tauri::command]
pub fn git_ssh_key(app: AppHandle) -> Result<Option<SshKeyView>, String> {
    saved_key(&app)
}

#[tauri::command(async)]
pub fn git_create_ssh_key(app: AppHandle) -> Result<SshKeyView, String> {
    if let Some(key) = saved_key(&app)? {
        return Ok(key);
    }
    let path = key_path(&app)?;
    if path.exists() {
        return Err("A damaged SSH key is in the way. Delete the key and create it again.".to_string());
    }
    if let Some(directory) = path.parent() {
        std::fs::create_dir_all(directory)
            .and_then(|_| make_private(directory))
            .map_err(|error| format!("Could not create the key folder: {error}"))?;
    }
    let output = program("ssh-keygen")
        .args(["-q", "-t", "ed25519", "-N", "", "-C", KEY_COMMENT, "-f"])
        .arg(&path)
        .output()
        .map_err(|error| ssh::start_error(&error))?;
    if !output.status.success() {
        return Err(format!("Could not create the SSH key: {}", String::from_utf8_lossy(&output.stderr).trim()));
    }
    saved_key(&app)?.ok_or_else(|| "Could not read the new SSH key".to_string())
}

#[tauri::command]
pub fn git_delete_ssh_key(app: AppHandle) -> Result<(), String> {
    for path in [key_path(&app)?, public_key_path(&app)?] {
        if path.exists() {
            std::fs::remove_file(&path).map_err(|error| format!("Could not delete the SSH key: {error}"))?;
        }
    }
    Ok(())
}
