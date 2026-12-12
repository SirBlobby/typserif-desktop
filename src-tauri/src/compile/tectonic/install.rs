use std::fs;
use std::io::{Cursor, Read};
use std::path::{Path, PathBuf};
use std::time::Duration;

use tauri::{AppHandle, Manager};

use super::{set_engine, Engine};
use crate::drive::workspace::content_hash;

pub const VERSION: &str = "0.17.0";

const DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(300);
const MAX_ARCHIVE_BYTES: u64 = 64 * 1024 * 1024;
const MAX_PROGRAM_BYTES: u64 = 256 * 1024 * 1024;
const PROGRAM_NAME: &str = if cfg!(windows) { "tectonic.exe" } else { "tectonic" };

fn release() -> Option<(&'static str, &'static str)> {
    match (std::env::consts::OS, std::env::consts::ARCH) {
        ("linux", "x86_64") => Some(("x86_64-unknown-linux-musl.tar.gz", "8533d07f9ccbd7a65824b9e0459041bca34af1eb33daba48f59215593753a3b7")),
        ("linux", "aarch64") => Some(("aarch64-unknown-linux-musl.tar.gz", "b10954a95404f3ab2328d2fa59a5ebab8e657f893fab096f98be8db7c0c979b8")),
        ("macos", "x86_64") => Some(("x86_64-apple-darwin.tar.gz", "7c90ef5b6ddb1eb1937e4337add5237b79338e4b9676459fa91187d24d6cdf80")),
        ("macos", "aarch64") => Some(("aarch64-apple-darwin.tar.gz", "a3f1cac7c5678f01661a92212f58480ae3b0634115d880dbc59e2953ded45667")),
        ("windows", "x86_64") => Some(("x86_64-pc-windows-msvc.zip", "f61ce51f0b0ade1015b7de7ef368541c5424e9756ecbd0d7af97d6d48030845f")),
        _ => None,
    }
}

pub fn is_supported() -> bool {
    release().is_some()
}

fn engine_folder(app: &AppHandle) -> Result<PathBuf, String> {
    app.path().app_data_dir().map(|folder| folder.join("tectonic")).map_err(|error| error.to_string())
}

pub fn connect(app: &AppHandle) {
    let Ok(folder) = engine_folder(app) else { return };
    let program = folder.join(PROGRAM_NAME);
    let _ = fs::remove_dir_all(folder.join("jobs"));
    set_engine(program.is_file().then_some(Engine { program, folder }));
}

fn download(suffix: &str, expected_hash: &str) -> Result<Vec<u8>, String> {
    let url = format!("https://github.com/tectonic-typesetting/tectonic/releases/download/tectonic%40{VERSION}/tectonic-{VERSION}-{suffix}");
    let response = ureq::AgentBuilder::new()
        .timeout(DOWNLOAD_TIMEOUT)
        .build()
        .get(&url)
        .call()
        .map_err(|_| "The LaTeX engine could not be downloaded. Check your connection and try again.".to_string())?;
    let mut archive = Vec::new();
    response
        .into_reader()
        .take(MAX_ARCHIVE_BYTES)
        .read_to_end(&mut archive)
        .map_err(|error| format!("The download stopped: {error}"))?;
    if content_hash(&archive) != expected_hash {
        return Err("The downloaded LaTeX engine does not match its checksum, so it was not installed.".to_string());
    }
    Ok(archive)
}

fn program_from_zip(archive: Vec<u8>) -> Result<Vec<u8>, String> {
    let mut archive = zip::ZipArchive::new(Cursor::new(archive)).map_err(|error| error.to_string())?;
    let file = archive.by_name(PROGRAM_NAME).map_err(|error| error.to_string())?;
    let mut program = Vec::new();
    file.take(MAX_PROGRAM_BYTES).read_to_end(&mut program).map_err(|error| error.to_string())?;
    Ok(program)
}

fn program_from_tar(archive: Vec<u8>) -> Result<Vec<u8>, String> {
    let mut archive = tar::Archive::new(flate2::read::GzDecoder::new(Cursor::new(archive)));
    for entry in archive.entries().map_err(|error| error.to_string())? {
        let entry = entry.map_err(|error| error.to_string())?;
        let is_program = entry.path().is_ok_and(|path| path.file_name().is_some_and(|name| name == PROGRAM_NAME));
        if is_program {
            let mut program = Vec::new();
            entry.take(MAX_PROGRAM_BYTES).read_to_end(&mut program).map_err(|error| error.to_string())?;
            return Ok(program);
        }
    }
    Err("The archive does not contain the LaTeX engine".to_string())
}

fn write_program(folder: &Path, program: &[u8]) -> std::io::Result<()> {
    fs::create_dir_all(folder)?;
    let staging = folder.join("tectonic.installing");
    fs::write(&staging, program)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&staging, fs::Permissions::from_mode(0o755))?;
    }
    fs::rename(&staging, folder.join(PROGRAM_NAME))
}

pub fn install(app: &AppHandle) -> Result<(), String> {
    let (suffix, expected_hash) = release().ok_or("There is no LaTeX engine for this computer")?;
    let archive = download(suffix, expected_hash)?;
    let program = if suffix.ends_with(".zip") { program_from_zip(archive)? } else { program_from_tar(archive)? };
    write_program(&engine_folder(app)?, &program).map_err(|error| format!("The LaTeX engine could not be installed: {error}"))?;
    connect(app);
    Ok(())
}

pub fn remove(app: &AppHandle) -> Result<(), String> {
    set_engine(None);
    let folder = engine_folder(app)?;
    if !folder.exists() {
        return Ok(());
    }
    fs::remove_dir_all(folder).map_err(|error| {
        connect(app);
        format!("The LaTeX engine could not be removed: {error}")
    })
}
