use std::collections::HashMap;
use std::fs::File;
use std::io::Write;
use std::path::Path;

use serde::Serialize;
use tauri::{AppHandle, State};
use walkdir::WalkDir;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

use crate::accounts::spaces::in_space;
use crate::cloud::credentials;
use crate::cloud::mirror::cloud::{Connection, Snapshot};
use crate::cloud::mirror::layout::{safe_name, TRASH_FOLDER};
use crate::cloud::mirror::records::Kind;
use crate::cloud::sync;
use crate::db::Store;
use crate::drive::workspace::workspace_root;

const WORKSPACE_FOLDER: &str = "workspace";
const FONTS_FOLDER: &str = "fonts";
const REFERENCES_FILE: &str = "references/device.bib";
const CLOUD_FOLDER: &str = "cloud";
const TEAMS_FOLDER: &str = "Teams";

#[derive(Serialize, Default)]
pub struct BackupReport {
    files: usize,
    cloud_items: usize,
    problems: Vec<String>,
}

struct Archive {
    writer: ZipWriter<File>,
    report: BackupReport,
}

impl Archive {
    fn options() -> SimpleFileOptions {
        SimpleFileOptions::default().compression_method(CompressionMethod::Deflated).large_file(true)
    }

    fn add(&mut self, name: &str, data: &[u8]) {
        let result = self.writer.start_file(name, Self::options()).map_err(|e| e.to_string()).and_then(|_| self.writer.write_all(data).map_err(|e| e.to_string()));
        match result {
            Ok(()) => self.report.files += 1,
            Err(error) => self.report.problems.push(format!("{name}: {error}")),
        }
    }

    fn add_folder(&mut self, source: &Path, prefix: &str) {
        for entry in WalkDir::new(source).follow_links(false).into_iter().filter_entry(|entry| entry.file_name() != TRASH_FOLDER) {
            let Ok(entry) = entry else { continue };
            if !entry.file_type().is_file() {
                continue;
            }
            let Ok(relative) = entry.path().strip_prefix(source) else { continue };
            let name = format!("{prefix}/{}", relative.to_string_lossy().replace('\\', "/"));
            match std::fs::read(entry.path()) {
                Ok(data) => self.add(&name, &data),
                Err(error) => self.report.problems.push(format!("{name}: {error}")),
            }
        }
    }
}

fn folder_paths(snapshot: &Snapshot) -> HashMap<String, String> {
    let by_id: HashMap<&str, _> = snapshot.folders.iter().map(|folder| (folder.id.as_str(), folder)).collect();
    snapshot
        .folders
        .iter()
        .map(|folder| {
            let mut parts = Vec::new();
            let mut current = Some(folder);
            while let Some(entry) = current.filter(|_| parts.len() < 64) {
                parts.push(safe_name(&entry.name));
                current = entry.parent_id.as_deref().and_then(|id| by_id.get(id).copied());
            }
            parts.reverse();
            (folder.id.clone(), parts.join("/"))
        })
        .collect()
}

fn add_space(archive: &mut Archive, connection: &Connection, base: &str) -> Result<(), String> {
    let snapshot = connection.owned_snapshot()?;
    let paths = folder_paths(&snapshot);
    for item in &snapshot.items {
        let folder = item.folder_id.as_ref().and_then(|id| paths.get(id)).map(|path| format!("{base}/{path}")).unwrap_or_else(|| base.to_string());
        let name = safe_name(&item.name);
        let result = match item.kind {
            Kind::Document => sync::pull_document(connection.server_url, connection.token, &item.id).map(|document| {
                let extension = if document.language == "latex" { "tex" } else { "typ" };
                archive.add(&format!("{folder}/{name}.{extension}"), document.content.as_bytes());
            }),
            Kind::Drawing => connection.drawing_file(&item.id).map(|scene| archive.add(&format!("{folder}/{name}.excalidraw"), scene.as_bytes())),
            Kind::Project => sync::get_manifest(connection.server_url, connection.token, &item.id).and_then(|manifest| {
                for file in manifest.files {
                    let content = sync::pull_file(connection.server_url, connection.token, &item.id, &file.path)?;
                    archive.add(&format!("{folder}/{name}/{}", file.path), &content.bytes()?);
                }
                Ok(())
            }),
            Kind::Folder => Ok(()),
        };
        match result {
            Ok(()) => archive.report.cloud_items += 1,
            Err(error) => archive.report.problems.push(format!("{}: {error}", item.name)),
        }
    }
    Ok(())
}

fn add_cloud(archive: &mut Archive, server_url: &str, token: &str) {
    let connection = Connection { server_url, token };
    if let Err(error) = in_space(None, || add_space(archive, &connection, CLOUD_FOLDER)) {
        archive.report.problems.push(format!("Typserif: {error}"));
    }
    let teams = in_space(None, || sync::list_spaces(server_url, token)).unwrap_or_default();
    for team in teams {
        let base = format!("{CLOUD_FOLDER}/{TEAMS_FOLDER}/{}", safe_name(&team.name));
        if let Err(error) = in_space(Some(team.id.clone()), || add_space(archive, &connection, &base)) {
            archive.report.problems.push(format!("{}: {error}", team.name));
        }
    }
}

#[tauri::command(async)]
pub fn create_backup(app: AppHandle, store: State<'_, Store>, destination: String, include_cloud: bool) -> Result<BackupReport, String> {
    if !destination.to_lowercase().ends_with(".zip") {
        return Err("Save the backup as a .zip file".to_string());
    }
    let file = File::create(&destination).map_err(|e| format!("Could not create the backup: {e}"))?;
    let mut archive = Archive { writer: ZipWriter::new(file), report: BackupReport::default() };

    archive.add_folder(&workspace_root(&app, &store)?, WORKSPACE_FOLDER);
    if let Some(fonts) = crate::fonts::user::folder() {
        archive.add_folder(fonts, FONTS_FOLDER);
    }
    match crate::citations::library::export_bibtex(&store, None) {
        Ok(bibtex) if !bibtex.trim().is_empty() => archive.add(REFERENCES_FILE, bibtex.as_bytes()),
        Ok(_) => {}
        Err(error) => archive.report.problems.push(format!("References: {error}")),
    }
    if include_cloud {
        match credentials(&app, &store) {
            Ok((server_url, token)) => add_cloud(&mut archive, &server_url, &token),
            Err(error) => archive.report.problems.push(error),
        }
    }

    archive.writer.finish().map_err(|e| format!("Could not finish the backup: {e}"))?;
    Ok(archive.report)
}
