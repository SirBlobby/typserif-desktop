mod archive;
pub mod documents;
pub mod dropped;

use std::path::Path;

use tauri::{AppHandle, State};

use crate::db::Store;
use crate::join_path;
use crate::drive::workspace::{self, ProjectMeta};
use archive::ArchiveFile;

const DEFAULT_NAME: &str = "Imported project";
const MANIFEST: &str = "typst.toml";
const MAIN_FILES: [&str; 2] = ["main.typ", "main.tex"];
const FORBIDDEN_CHARACTERS: [char; 9] = ['/', '\\', ':', '*', '?', '"', '<', '>', '|'];

fn project_name(source: &Path) -> String {
    let stem = source.file_stem().and_then(|stem| stem.to_str()).unwrap_or_default();
    let name = stem.replace(FORBIDDEN_CHARACTERS, "-");
    let name = name.trim().trim_matches('.');
    if name.is_empty() {
        DEFAULT_NAME.to_string()
    } else {
        name.to_string()
    }
}

fn declared_entrypoint(files: &[ArchiveFile]) -> Option<String> {
    let manifest = files.iter().find(|file| file.path == MANIFEST)?;
    let table: toml::Table = std::str::from_utf8(&manifest.data).ok()?.parse().ok()?;
    let entrypoint = table.get("package")?.get("entrypoint")?.as_str()?;
    Some(entrypoint.trim_start_matches("./").to_string())
}

fn choose_entrypoint(files: &[ArchiveFile]) -> Option<String> {
    let exists = |path: &str| files.iter().any(|file| file.path == path);
    if let Some(declared) = declared_entrypoint(files).filter(|path| exists(path)) {
        return Some(declared);
    }
    if let Some(main_file) = MAIN_FILES.into_iter().find(|path| exists(path)) {
        return Some(main_file.to_string());
    }
    files
        .iter()
        .map(|file| &file.path)
        .filter(|path| workspace::is_document_file(path))
        .min_by_key(|path| (path.matches('/').count(), path.as_str()))
        .cloned()
}

fn write_files(directory: &Path, files: &[ArchiveFile]) -> Result<(), String> {
    for file in files {
        let destination = workspace::project_file_path(directory, &file.path)?;
        if let Some(parent) = destination.parent() {
            std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
        }
        std::fs::write(&destination, &file.data).map_err(|error| error.to_string())?;
    }
    workspace::ensure_project_marker(directory)
}

#[tauri::command(async)]
pub fn import_zip_project(app: AppHandle, store: State<'_, Store>, parent: String, source: String) -> Result<String, String> {
    let source = Path::new(&source);
    let name = project_name(source);
    let path = join_path(&parent, &name);
    let directory = workspace::workspace_path(&app, &store, &path)?;
    if directory.exists() {
        return Err(format!("'{name}' already exists"));
    }

    let files = archive::unpack(source)?;
    let entrypoint = choose_entrypoint(&files).ok_or("The archive has no Typst or LaTeX files")?;

    std::fs::create_dir_all(&directory).map_err(|error| error.to_string())?;
    let created = write_files(&directory, &files)
        .and_then(|_| store.save_meta(&path, &ProjectMeta { entrypoint, ..Default::default() }));
    if let Err(error) = created {
        let _ = std::fs::remove_dir_all(&directory);
        return Err(error);
    }
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(path: &str, text: &str) -> ArchiveFile {
        ArchiveFile { path: path.to_string(), data: text.as_bytes().to_vec() }
    }

    #[test]
    fn names_come_from_the_archive() {
        assert_eq!(project_name(Path::new("/downloads/thesis.zip")), "thesis");
        assert_eq!(project_name(Path::new("")), DEFAULT_NAME);
    }

    #[test]
    fn the_manifest_entrypoint_wins() {
        let manifest = "[package]\nentrypoint = \"src/lib.typ\"\n";
        let files = vec![file("typst.toml", manifest), file("src/lib.typ", ""), file("main.typ", "")];
        assert_eq!(choose_entrypoint(&files).as_deref(), Some("src/lib.typ"));
    }

    #[test]
    fn the_document_closest_to_the_root_is_used_without_a_main_file() {
        let files = vec![file("chapters/one.typ", ""), file("thesis.typ", ""), file("logo.png", "")];
        assert_eq!(choose_entrypoint(&files).as_deref(), Some("thesis.typ"));
        assert_eq!(choose_entrypoint(&[file("logo.png", "")]), None);
    }
}
