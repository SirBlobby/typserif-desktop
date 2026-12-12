use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{OnceLock, RwLock};

use serde::Serialize;
use tauri::{AppHandle, Manager};
use typst::foundations::Bytes;
use typst::text::{Font, FontStyle};

const FOLDER_NAME: &str = "fonts";
const FONT_EXTENSIONS: [&str; 4] = ["ttf", "otf", "ttc", "otc"];
const MAX_FONT_BYTES: u64 = 50 * 1024 * 1024;

static FOLDER: OnceLock<PathBuf> = OnceLock::new();
static LOADED: RwLock<Option<Vec<Font>>> = RwLock::new(None);

#[derive(Serialize)]
pub struct FontStyleEntry {
    pub file_name: String,
    pub weight: u16,
    pub italic: bool,
    pub size_bytes: u64,
}

#[derive(Serialize)]
pub struct FontFamilyEntry {
    pub family: String,
    pub styles: Vec<FontStyleEntry>,
}

pub fn connect(app: &AppHandle) {
    if let Ok(data) = app.path().app_data_dir() {
        let folder = data.join(FOLDER_NAME);
        let _ = std::fs::create_dir_all(&folder);
        let _ = FOLDER.set(folder);
    }
}

pub fn folder() -> Option<&'static PathBuf> {
    FOLDER.get()
}

fn is_font_file(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| FONT_EXTENSIONS.contains(&extension.to_lowercase().as_str()))
}

fn font_files() -> Vec<PathBuf> {
    let Some(folder) = folder() else { return Vec::new() };
    let Ok(entries) = std::fs::read_dir(folder) else { return Vec::new() };
    let mut files: Vec<PathBuf> = entries.filter_map(|entry| entry.ok()).map(|entry| entry.path()).filter(|path| is_font_file(path)).collect();
    files.sort();
    files
}

fn fonts_in(path: &Path) -> Vec<Font> {
    std::fs::read(path).map(|data| Font::iter(Bytes::new(data)).collect()).unwrap_or_default()
}

pub fn user_fonts() -> Vec<Font> {
    if let Ok(loaded) = LOADED.read() {
        if let Some(fonts) = loaded.as_ref() {
            return fonts.clone();
        }
    }
    let fonts: Vec<Font> = font_files().iter().flat_map(|path| fonts_in(path)).collect();
    if let Ok(mut loaded) = LOADED.write() {
        *loaded = Some(fonts.clone());
    }
    fonts
}

fn forget_loaded() {
    if let Ok(mut loaded) = LOADED.write() {
        *loaded = None;
    }
}

fn unique_destination(folder: &Path, name: &str) -> PathBuf {
    let candidate = folder.join(name);
    if !candidate.exists() {
        return candidate;
    }
    let (stem, extension) = name.rsplit_once('.').unwrap_or((name, "ttf"));
    (1..).map(|index| folder.join(format!("{stem}-{index}.{extension}"))).find(|path| !path.exists()).unwrap_or(candidate)
}

fn checked_font(name: &str, data: &[u8]) -> Result<String, String> {
    let safe_name = name.replace(['/', '\\'], "-");
    if !is_font_file(Path::new(&safe_name)) {
        return Err(format!("'{safe_name}' is not a TTF, OTF, TTC or OTC font"));
    }
    if Font::iter(Bytes::new(data.to_vec())).next().is_none() {
        return Err(format!("'{safe_name}' could not be read as a font"));
    }
    Ok(safe_name)
}

pub fn add_font_bytes(name: &str, data: Vec<u8>) -> Result<(), String> {
    let folder = folder().ok_or("The fonts folder is not ready")?;
    let safe_name = checked_font(name, &data)?;
    std::fs::write(unique_destination(folder, &safe_name), data).map_err(|e| e.to_string())?;
    forget_loaded();
    Ok(())
}

pub fn replace_font_bytes(name: &str, data: Vec<u8>) -> Result<(), String> {
    let folder = folder().ok_or("The fonts folder is not ready")?;
    let safe_name = checked_font(name, &data)?;
    std::fs::write(folder.join(safe_name), data).map_err(|e| e.to_string())?;
    forget_loaded();
    Ok(())
}

#[tauri::command]
pub fn list_user_fonts() -> Vec<FontFamilyEntry> {
    let mut families: BTreeMap<String, Vec<FontStyleEntry>> = BTreeMap::new();
    for path in font_files() {
        let size_bytes = std::fs::metadata(&path).map(|metadata| metadata.len()).unwrap_or(0);
        let file_name = path.file_name().map(|name| name.to_string_lossy().to_string()).unwrap_or_default();
        for font in fonts_in(&path) {
            let info = font.info();
            families.entry(info.family.clone()).or_default().push(FontStyleEntry {
                file_name: file_name.clone(),
                weight: info.variant.weight.to_number(),
                italic: info.variant.style != FontStyle::Normal,
                size_bytes,
            });
        }
    }
    families
        .into_iter()
        .map(|(family, mut styles)| {
            styles.sort_by_key(|style| (style.italic, style.weight));
            FontFamilyEntry { family, styles }
        })
        .collect()
}

#[tauri::command]
pub fn add_user_fonts(sources: Vec<String>) -> Result<usize, String> {
    let mut added = 0;
    for source in sources {
        let path = Path::new(&source);
        let size = std::fs::metadata(path).map_err(|e| e.to_string())?.len();
        if size > MAX_FONT_BYTES {
            return Err(format!("'{source}' is larger than 50 MB"));
        }
        let name = path.file_name().map(|name| name.to_string_lossy().to_string()).unwrap_or_default();
        add_font_bytes(&name, std::fs::read(path).map_err(|e| e.to_string())?)?;
        added += 1;
    }
    Ok(added)
}

#[tauri::command]
pub fn remove_user_fonts(file_names: Vec<String>) -> Result<(), String> {
    let folder = folder().ok_or("The fonts folder is not ready")?;
    for name in file_names {
        if name.contains(['/', '\\']) || !is_font_file(Path::new(&name)) {
            return Err(format!("'{name}' is not a font in the fonts folder"));
        }
        let path = folder.join(&name);
        if path.exists() {
            std::fs::remove_file(path).map_err(|e| e.to_string())?;
        }
    }
    forget_loaded();
    Ok(())
}

#[tauri::command]
pub fn user_fonts_folder() -> Option<String> {
    folder().map(|path| path.to_string_lossy().to_string())
}
