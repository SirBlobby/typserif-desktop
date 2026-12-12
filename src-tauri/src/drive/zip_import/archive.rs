use std::fs::File;
use std::io::{Cursor, Read, Seek};
use std::path::{Component, Path};

const MAX_FILES: usize = 5000;
const BYTES_PER_MB: u64 = 1024 * 1024;
const MAX_FILE_MB: u64 = 200;
const MAX_TOTAL_MB: u64 = 1000;
const MAC_RESOURCE_FOLDER: &str = "__MACOSX";

pub struct ArchiveFile {
    pub path: String,
    pub data: Vec<u8>,
}

fn archive_path(name: &Path) -> Option<String> {
    let parts: Vec<&str> = name
        .components()
        .map(|part| match part {
            Component::Normal(segment) => segment.to_str(),
            _ => None,
        })
        .collect::<Option<_>>()?;
    let hidden = parts.iter().any(|part| part.starts_with('.') || *part == MAC_RESOURCE_FOLDER);
    (!parts.is_empty() && !hidden).then(|| parts.join("/"))
}

fn without_shared_folder(files: Vec<ArchiveFile>) -> Vec<ArchiveFile> {
    let Some(folder) = files.first().and_then(|file| file.path.split_once('/')).map(|(folder, _)| format!("{folder}/")) else {
        return files;
    };
    if !files.iter().all(|file| file.path.starts_with(&folder)) {
        return files;
    }
    files
        .into_iter()
        .map(|file| ArchiveFile { path: file.path[folder.len()..].to_string(), data: file.data })
        .collect()
}

pub fn unpack(source: &Path) -> Result<Vec<ArchiveFile>, String> {
    let file = File::open(source).map_err(|error| error.to_string())?;
    unpack_from(file)
}

pub fn unpack_bytes(data: Vec<u8>) -> Result<Vec<ArchiveFile>, String> {
    unpack_from(Cursor::new(data))
}

fn unpack_from(reader: impl Read + Seek) -> Result<Vec<ArchiveFile>, String> {
    let mut archive = zip::ZipArchive::new(reader).map_err(|_| "This file is not a valid ZIP archive".to_string())?;

    let mut files = Vec::new();
    let mut total_bytes: u64 = 0;
    for index in 0..archive.len() {
        let mut entry = archive
            .by_index(index)
            .map_err(|_| "The archive could not be read. Encrypted archives are not supported.".to_string())?;
        if entry.is_dir() || entry.is_symlink() {
            continue;
        }
        let Some(path) = entry.enclosed_name().as_deref().and_then(archive_path) else {
            continue;
        };
        if files.len() >= MAX_FILES {
            return Err(format!("The archive has more than {MAX_FILES} files"));
        }
        let mut data = Vec::new();
        (&mut entry)
            .take(MAX_FILE_MB * BYTES_PER_MB + 1)
            .read_to_end(&mut data)
            .map_err(|_| format!("{path} could not be unpacked"))?;
        if data.len() as u64 > MAX_FILE_MB * BYTES_PER_MB {
            return Err(format!("{path} is larger than {MAX_FILE_MB} MB"));
        }
        total_bytes += data.len() as u64;
        if total_bytes > MAX_TOTAL_MB * BYTES_PER_MB {
            return Err(format!("The unpacked files are larger than {MAX_TOTAL_MB} MB"));
        }
        files.push(ArchiveFile { path, data });
    }
    Ok(without_shared_folder(files))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(path: &str) -> ArchiveFile {
        ArchiveFile { path: path.to_string(), data: Vec::new() }
    }

    fn paths(files: Vec<ArchiveFile>) -> Vec<String> {
        files.into_iter().map(|file| file.path).collect()
    }

    #[test]
    fn hidden_and_unsafe_paths_are_skipped() {
        assert_eq!(archive_path(Path::new("paper/main.typ")).as_deref(), Some("paper/main.typ"));
        assert_eq!(archive_path(Path::new("__MACOSX/paper/main.typ")), None);
        assert_eq!(archive_path(Path::new(".git/config")), None);
        assert_eq!(archive_path(Path::new("../main.typ")), None);
    }

    #[test]
    fn a_folder_shared_by_every_file_is_removed() {
        assert_eq!(paths(without_shared_folder(vec![file("repo/main.typ"), file("repo/img/a.png")])), vec!["main.typ", "img/a.png"]);
        assert_eq!(paths(without_shared_folder(vec![file("repo/main.typ"), file("other.typ")])), vec!["repo/main.typ", "other.typ"]);
    }
}
