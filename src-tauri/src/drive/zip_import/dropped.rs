use std::path::Path;

use tauri::{AppHandle, State};

use super::archive::{self, ArchiveFile};
use crate::drive::assets::{import_paths, unique_destination};
use crate::db::Store;
use crate::drive::workspace;

fn is_zip(source: &str) -> bool {
    let path = Path::new(source);
    path.is_file() && path.extension().is_some_and(|extension| extension.eq_ignore_ascii_case("zip"))
}

fn write_without_replacing(folder: &Path, files: &[ArchiveFile]) -> Result<Vec<String>, String> {
    let mut written = Vec::new();
    for file in files {
        let wanted = workspace::project_file_path(folder, &file.path)?;
        let (Some(parent), Some(name)) = (wanted.parent(), wanted.file_name().and_then(|name| name.to_str())) else {
            continue;
        };
        std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
        let destination = unique_destination(parent, name);
        std::fs::write(&destination, &file.data).map_err(|error| error.to_string())?;
        let relative = destination.strip_prefix(folder).map_err(|error| error.to_string())?;
        written.push(relative.to_string_lossy().replace('\\', "/"));
    }
    Ok(written)
}

#[tauri::command(async)]
pub fn import_dropped(app: AppHandle, store: State<'_, Store>, parent: String, sources: Vec<String>) -> Result<Vec<String>, String> {
    let folder = workspace::workspace_path(&app, &store, &parent)?;
    let (archives, others): (Vec<String>, Vec<String>) = sources.into_iter().partition(|source| is_zip(source));
    let unpacked = archives
        .iter()
        .map(|source| archive::unpack(Path::new(source)))
        .collect::<Result<Vec<_>, String>>()?;

    let mut imported = import_paths(&others, &folder)?;
    for files in &unpacked {
        imported.extend(write_without_replacing(&folder, files)?);
    }
    Ok(imported)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn existing_files_are_kept() {
        let folder = std::env::temp_dir().join(format!("typserif-dropped-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join("main.typ"), "old").unwrap();
        let files = vec![
            ArchiveFile { path: "main.typ".to_string(), data: b"new".to_vec() },
            ArchiveFile { path: "images/logo.svg".to_string(), data: b"logo".to_vec() },
        ];

        let written = write_without_replacing(&folder, &files).unwrap();
        let kept = std::fs::read_to_string(folder.join("main.typ")).unwrap();
        std::fs::remove_dir_all(&folder).unwrap();

        assert_eq!(kept, "old");
        assert_eq!(written, vec!["main-2.typ", "images/logo.svg"]);
    }
}
