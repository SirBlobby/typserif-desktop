const ALLOWED_EXTENSIONS: [&str; 3] = ["bib", "yml", "yaml"];

#[tauri::command]
pub fn save_bibliography_file(destination: String, text: String) -> Result<(), String> {
    let extension = std::path::Path::new(&destination)
        .extension()
        .map(|extension| extension.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    if !ALLOWED_EXTENSIONS.contains(&extension.as_str()) {
        return Err("Save the references as a .bib or .yml file".to_string());
    }
    std::fs::write(&destination, text).map_err(|e| e.to_string())
}
