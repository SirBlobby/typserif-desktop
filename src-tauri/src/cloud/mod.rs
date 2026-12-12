pub mod drive;
pub mod library;
pub mod linked_sync;
pub mod links;
pub mod mirror;
pub mod requests;
pub mod sharing;
pub mod socket;
pub mod sync;

use tauri::AppHandle;

use crate::db::Store;
use crate::drive::workspace::load_settings;

pub fn credentials(app: &AppHandle, store: &Store) -> Result<(String, String), String> {
    let settings = load_settings(app, store)?;
    let token = settings.device_token.ok_or("Not signed in to Typserif")?;
    Ok((settings.server_url, token))
}
