use std::collections::hash_map::DefaultHasher;
use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::sync::{Mutex, OnceLock};

use base64::{engine::general_purpose::STANDARD as BASE64, Engine as _};
use serde_json::Value;

use super::drawings::{is_drawing_file, DRAWING_EXTENSION};

const IMAGES_KEY: &str = "typserif";
const SVG_KEY: &str = "svg";
const PNG_KEY: &str = "png";
const KEEP_PNG_KEY: &str = "keepPng";
const UNSAFE_CHARACTERS: [char; 9] = ['\\', '/', ':', '*', '?', '"', '<', '>', '|'];

pub struct EmbeddedImages {
    pub svg: Option<Vec<u8>>,
    pub png: Option<Vec<u8>>,
}

type ImageCache = Mutex<HashMap<String, (u64, Vec<(String, Vec<u8>)>)>>;

fn collapse_runs(text: &str, matches: impl Fn(char) -> bool) -> String {
    let mut output = String::with_capacity(text.len());
    let mut in_run = false;
    for character in text.chars() {
        if matches(character) {
            if !in_run {
                output.push('-');
            }
            in_run = true;
        } else {
            output.push(character);
            in_run = false;
        }
    }
    output
}

pub fn image_name(title: &str, extension: &str) -> String {
    let without_unsafe = collapse_runs(title.trim(), |character| UNSAFE_CHARACTERS.contains(&character));
    let base = collapse_runs(&without_unsafe, char::is_whitespace);
    let base = if base.is_empty() { "drawing".to_string() } else { base };
    format!("{base}.{extension}")
}

pub fn embedded_images(scene: &[u8]) -> EmbeddedImages {
    let parsed: Value = serde_json::from_slice(scene).unwrap_or(Value::Null);
    let images = parsed.get(IMAGES_KEY);
    EmbeddedImages {
        svg: images.and_then(|images| images.get(SVG_KEY)).and_then(Value::as_str).map(|svg| svg.as_bytes().to_vec()),
        png: images.and_then(|images| images.get(PNG_KEY)).and_then(Value::as_str).and_then(|png| BASE64.decode(png).ok()),
    }
}

pub fn without_images(scene: &str) -> String {
    let Ok(mut parsed) = serde_json::from_str::<Value>(scene) else { return scene.to_string() };
    if let Some(object) = parsed.as_object_mut() {
        object.remove(IMAGES_KEY);
    }
    serde_json::to_string_pretty(&parsed).unwrap_or_else(|_| scene.to_string())
}

pub fn with_images(scene: &str, svg: Option<&str>, png: Option<&[u8]>) -> String {
    let Ok(mut parsed) = serde_json::from_str::<Value>(scene) else { return scene.to_string() };
    if let Some(object) = parsed.as_object_mut() {
        let mut images = serde_json::Map::new();
        images.insert(KEEP_PNG_KEY.to_string(), Value::Bool(png.is_some()));
        if let Some(svg) = svg {
            images.insert(SVG_KEY.to_string(), Value::String(svg.to_string()));
        }
        if let Some(png) = png {
            images.insert(PNG_KEY.to_string(), Value::String(BASE64.encode(png)));
        }
        object.insert(IMAGES_KEY.to_string(), Value::Object(images));
    }
    serde_json::to_string_pretty(&parsed).unwrap_or_else(|_| scene.to_string())
}

fn compile_images(path: &str, scene: &[u8]) -> Vec<(String, Vec<u8>)> {
    static CACHE: OnceLock<ImageCache> = OnceLock::new();
    let mut hasher = DefaultHasher::new();
    scene.hash(&mut hasher);
    let fingerprint = hasher.finish();
    let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    if let Some((known, images)) = cache.lock().ok().and_then(|map| map.get(path).cloned()) {
        if known == fingerprint {
            return images;
        }
    }

    let (folder, file) = path.rsplit_once('/').map_or(("", path), |(folder, file)| (folder, file));
    let title = &file[..file.len() - DRAWING_EXTENSION.len()];
    let prefix = if folder.is_empty() { String::new() } else { format!("{folder}/") };
    let embedded = embedded_images(scene);
    let mut images = Vec::new();
    if let Some(svg) = embedded.svg {
        images.push((format!("{prefix}{}", image_name(title, "svg")), svg));
    }
    if let Some(png) = embedded.png {
        images.push((format!("{prefix}{}", image_name(title, "png")), png));
    }
    if let Ok(mut map) = cache.lock() {
        map.insert(path.to_string(), (fingerprint, images.clone()));
    }
    images
}

pub fn drawing_svg(path: &str, scene: &[u8]) -> Option<Vec<u8>> {
    compile_images(path, scene).into_iter().find(|(name, _)| name.ends_with(".svg")).map(|(_, bytes)| bytes)
}

pub fn add_drawing_images(files: &mut HashMap<String, Vec<u8>>) {
    let drawings: Vec<(String, Vec<u8>)> = files
        .iter()
        .filter(|(path, _)| is_drawing_file(path))
        .map(|(path, scene)| (path.clone(), scene.clone()))
        .collect();
    for (path, scene) in drawings {
        for (name, bytes) in compile_images(&path, &scene) {
            files.entry(name).or_insert(bytes);
        }
    }
}
