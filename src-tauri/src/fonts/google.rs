use std::io::Read;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use serde::Serialize;
use serde_json::Value;
use typst::foundations::Bytes;
use typst::text::{Font, FontStyle};

const CATALOG_URL: &str = "https://fonts.google.com/metadata/fonts";
const STYLESHEET_URL: &str = "https://fonts.googleapis.com/css2";
const FONT_FILE_PREFIX: &str = "https://fonts.gstatic.com/";
const SAFETY_PREFIX: &str = ")]}'";
const CATALOG_LIFETIME: Duration = Duration::from_secs(24 * 60 * 60);
const REQUEST_TIMEOUT: Duration = Duration::from_secs(30);
const MAX_FONT_FILE_BYTES: u64 = 30 * 1024 * 1024;
const MAX_CATALOG_BYTES: u64 = 50 * 1024 * 1024;
const MAX_RESULTS: usize = 40;
const UNREACHABLE: &str = "Could not reach Google Fonts. Check the internet connection, or add the font files instead.";
const UNREADABLE: &str = "Google Fonts sent an answer this app does not understand. Add the font files instead.";

#[derive(Clone, Serialize)]
pub struct GoogleFamily {
    pub family: String,
    pub category: String,
    pub styles: Vec<String>,
    #[serde(skip)]
    popularity: i64,
}

struct CachedCatalog {
    loaded_at: Instant,
    families: Arc<Vec<GoogleFamily>>,
}

fn catalog_cache() -> &'static Mutex<Option<CachedCatalog>> {
    static CATALOG: OnceLock<Mutex<Option<CachedCatalog>>> = OnceLock::new();
    CATALOG.get_or_init(|| Mutex::new(None))
}

fn agent() -> ureq::Agent {
    ureq::AgentBuilder::new().timeout(REQUEST_TIMEOUT).redirects(3).build()
}

fn get_bytes(url: &str, limit: u64) -> Result<Vec<u8>, String> {
    let response = agent().get(url).call().map_err(|_| UNREACHABLE.to_string())?;
    let mut bytes = Vec::new();
    response.into_reader().take(limit + 1).read_to_end(&mut bytes).map_err(|_| UNREACHABLE.to_string())?;
    if bytes.len() as u64 > limit {
        return Err("A Google font file is too large".to_string());
    }
    Ok(bytes)
}

fn parse_catalog(body: &str) -> Result<Vec<GoogleFamily>, String> {
    let json = body.trim_start().strip_prefix(SAFETY_PREFIX).unwrap_or(body);
    let value: Value = serde_json::from_str(json).map_err(|_| UNREADABLE.to_string())?;
    let list = value.get("familyMetadataList").and_then(Value::as_array).ok_or(UNREADABLE)?;
    Ok(list
        .iter()
        .filter_map(|entry| {
            Some(GoogleFamily {
                family: entry.get("family")?.as_str()?.to_string(),
                category: entry.get("category").and_then(Value::as_str).unwrap_or_default().to_string(),
                styles: entry.get("fonts")?.as_object()?.keys().cloned().collect(),
                popularity: entry.get("popularity").and_then(Value::as_i64).unwrap_or(i64::MAX),
            })
        })
        .collect())
}

fn catalog() -> Result<Arc<Vec<GoogleFamily>>, String> {
    if let Ok(cached) = catalog_cache().lock() {
        if let Some(catalog) = cached.as_ref().filter(|catalog| catalog.loaded_at.elapsed() < CATALOG_LIFETIME) {
            return Ok(catalog.families.clone());
        }
    }
    let bytes = get_bytes(CATALOG_URL, MAX_CATALOG_BYTES)?;
    let families = Arc::new(parse_catalog(&String::from_utf8_lossy(&bytes))?);
    if let Ok(mut cached) = catalog_cache().lock() {
        *cached = Some(CachedCatalog { loaded_at: Instant::now(), families: families.clone() });
    }
    Ok(families)
}

fn search_catalog(families: &[GoogleFamily], query: &str) -> Vec<GoogleFamily> {
    let query = query.trim().to_lowercase();
    let mut found: Vec<(usize, &GoogleFamily)> = families
        .iter()
        .filter_map(|family| family.family.to_lowercase().find(&query).map(|position| (position, family)))
        .collect();
    found.sort_by_key(|(position, family)| (*position != 0, family.popularity));
    found.into_iter().take(MAX_RESULTS).map(|(_, family)| family.clone()).collect()
}

fn style_axis(style: &str) -> Option<(u8, u16)> {
    let (weight, italic) = match style.strip_suffix('i') {
        Some(weight) => (weight, 1),
        None => (style, 0),
    };
    weight.parse().ok().map(|weight| (italic, weight))
}

fn stylesheet_url(family: &str, styles: &[String]) -> String {
    let mut axes: Vec<(u8, u16)> = styles.iter().filter_map(|style| style_axis(style)).collect();
    axes.sort_unstable();
    axes.dedup();
    let tuples: Vec<String> = axes.iter().map(|(italic, weight)| format!("{italic},{weight}")).collect();
    format!("{STYLESHEET_URL}?family={}:ital,wght@{}", family.replace(' ', "+"), tuples.join(";"))
}

fn font_file_urls(stylesheet: &str) -> Vec<String> {
    let mut urls = Vec::new();
    for part in stylesheet.split("url(").skip(1) {
        let Some(end) = part.find(')') else { continue };
        let url = part[..end].trim_matches(|character| character == '\'' || character == '"');
        if url.starts_with(FONT_FILE_PREFIX) && !urls.iter().any(|known| known == url) {
            urls.push(url.to_string());
        }
    }
    urls
}

fn file_name(family: &str, data: &[u8]) -> Result<String, String> {
    let font = Font::iter(Bytes::new(data.to_vec())).next().ok_or(UNREADABLE)?;
    let variant = font.info().variant;
    let italic = if variant.style == FontStyle::Normal { "" } else { "Italic" };
    Ok(format!("{}-{}{italic}.ttf", family.replace(' ', ""), variant.weight.to_number()))
}

#[tauri::command(async)]
pub fn google_fonts_search(query: String) -> Result<Vec<GoogleFamily>, String> {
    Ok(search_catalog(&catalog()?, &query))
}

#[tauri::command(async)]
pub fn google_fonts_install(family: String) -> Result<usize, String> {
    let families = catalog()?;
    let chosen = families
        .iter()
        .find(|candidate| candidate.family.eq_ignore_ascii_case(family.trim()))
        .ok_or_else(|| format!("Google Fonts has no family named {family}"))?;
    let stylesheet = get_bytes(&stylesheet_url(&chosen.family, &chosen.styles), MAX_CATALOG_BYTES)?;
    let urls = font_file_urls(&String::from_utf8_lossy(&stylesheet));
    if urls.is_empty() {
        return Err(UNREADABLE.to_string());
    }
    for url in &urls {
        let data = get_bytes(url, MAX_FONT_FILE_BYTES)?;
        let name = file_name(&chosen.family, &data)?;
        super::user::replace_font_bytes(&name, data)?;
    }
    Ok(urls.len())
}

#[cfg(test)]
mod tests {
    use super::{font_file_urls, stylesheet_url};

    #[test]
    fn builds_the_stylesheet_address() {
        let styles = vec!["400".to_string(), "700".to_string(), "400i".to_string()];
        assert_eq!(stylesheet_url("Roboto Slab", &styles), "https://fonts.googleapis.com/css2?family=Roboto+Slab:ital,wght@0,400;0,700;1,400");
    }

    #[test]
    fn keeps_only_google_font_files() {
        let css = "@font-face { src: url(https://fonts.gstatic.com/s/a.ttf); }\n@font-face { src: url('https://evil.example/b.ttf'); }";
        assert_eq!(font_file_urls(css), vec!["https://fonts.gstatic.com/s/a.ttf".to_string()]);
    }
}
