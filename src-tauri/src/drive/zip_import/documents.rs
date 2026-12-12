use std::path::Path;

use tauri::{AppHandle, State};

use super::archive::{self, ArchiveFile};
use super::{project_name, write_files};
use crate::db::Store;
use crate::join_path;
use crate::drive::workspace::{self, ProjectMeta};

const IMAGE_CALL: &str = "image(\"";
const TYPST_ENTRYPOINT: &str = "main.typ";
const LATEX_ENTRYPOINT: &str = "main.tex";

fn percent_decoded(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%' && index + 2 < bytes.len() {
            if let Ok(value) = u8::from_str_radix(&text[index + 1..index + 3], 16) {
                decoded.push(value);
                index += 3;
                continue;
            }
        }
        decoded.push(bytes[index]);
        index += 1;
    }
    String::from_utf8(decoded).unwrap_or_else(|_| text.to_string())
}

fn fix_image_paths(typst: &str) -> String {
    let mut output = String::with_capacity(typst.len());
    let mut rest = typst;
    while let Some(start) = rest.find(IMAGE_CALL) {
        let path_start = start + IMAGE_CALL.len();
        let Some(length) = rest[path_start..].find('"') else { break };
        output.push_str(&rest[..path_start]);
        output.push_str(&percent_decoded(&rest[path_start..path_start + length]));
        rest = &rest[path_start + length..];
    }
    output.push_str(rest);
    output
}

fn wrap_latex(body: &str) -> String {
    format!("\\documentclass{{article}}\n\\usepackage{{graphicx}}\n\\usepackage{{hyperref}}\n\n\\begin{{document}}\n\n{body}\n\\end{{document}}\n")
}

fn import_word(directory: &Path, source: &str, latex: bool) -> Result<String, String> {
    let entrypoint = if latex { LATEX_ENTRYPOINT } else { TYPST_ENTRYPOINT };
    let target = if latex { "latex" } else { "typst" };
    crate::compile::pandoc::run_pandoc(directory, &["-f", "docx", "-t", target, "-o", entrypoint, "--extract-media=.", source])?;
    if latex {
        let file = directory.join(entrypoint);
        let body = std::fs::read_to_string(&file).map_err(|e| e.to_string())?;
        std::fs::write(&file, wrap_latex(&body)).map_err(|e| e.to_string())?;
    }
    workspace::ensure_project_marker(directory)?;
    Ok(entrypoint.to_string())
}

fn unpack_notion(source: &Path) -> Result<Vec<ArchiveFile>, String> {
    let files = archive::unpack(source)?;
    let only_archives = !files.is_empty() && files.iter().all(|file| file.path.to_lowercase().ends_with(".zip"));
    if !only_archives {
        return Ok(files);
    }
    let mut inner = Vec::new();
    for file in files {
        inner.extend(archive::unpack_bytes(file.data)?);
    }
    Ok(inner)
}

fn import_notion(directory: &Path, source: &Path) -> Result<String, String> {
    let files = unpack_notion(source)?;
    let pages: Vec<String> = files.iter().filter_map(|file| file.path.strip_suffix(".md").map(str::to_string)).collect();
    if pages.is_empty() {
        return Err("This ZIP has no Markdown pages. Export from Notion as Markdown and CSV.".to_string());
    }
    write_files(directory, &files)?;
    let mut converted = Vec::with_capacity(pages.len());
    for stem in pages {
        let markdown = format!("{stem}.md");
        let typst = format!("{stem}.typ");
        crate::compile::pandoc::run_pandoc(directory, &["-f", "gfm", "-t", "typst", "-o", &typst, &markdown])?;
        let output = workspace::project_file_path(directory, &typst)?;
        let text = std::fs::read_to_string(&output).map_err(|e| e.to_string())?;
        std::fs::write(&output, fix_image_paths(&text)).map_err(|e| e.to_string())?;
        let _ = std::fs::remove_file(workspace::project_file_path(directory, &markdown)?);
        converted.push(typst);
    }
    converted.sort_by_key(|path| (path.matches('/').count(), path.to_lowercase()));
    Ok(converted.remove(0))
}

#[tauri::command(async)]
pub fn import_document_project(
    app: AppHandle,
    store: State<'_, Store>,
    parent: String,
    source: String,
    language: Option<String>,
) -> Result<String, String> {
    let source_path = Path::new(&source);
    let name = project_name(source_path);
    let path = join_path(&parent, &name);
    let directory = workspace::workspace_path(&app, &store, &path)?;
    if directory.exists() {
        return Err(format!("'{name}' already exists"));
    }
    let is_notion = source.to_lowercase().ends_with(".zip");
    let is_word = source.to_lowercase().ends_with(".docx");
    if !is_notion && !is_word {
        return Err("Choose a Word file (.docx) or a Notion export (.zip)".to_string());
    }

    std::fs::create_dir_all(&directory).map_err(|error| error.to_string())?;
    let latex = !is_notion && language.as_deref() == Some("latex");
    let created = if is_notion { import_notion(&directory, source_path) } else { import_word(&directory, &source, latex) }
        .and_then(|entrypoint| store.save_meta(&path, &ProjectMeta { entrypoint, ..Default::default() }));
    if let Err(error) = created {
        let _ = std::fs::remove_dir_all(&directory);
        return Err(error);
    }
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_image_paths_only() {
        let typst = "See 50%25 #image(\"My%20Page/photo%20one.png\") here";
        assert_eq!(fix_image_paths(typst), "See 50%25 #image(\"My Page/photo one.png\") here");
    }
}
