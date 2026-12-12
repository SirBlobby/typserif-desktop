use serde::{Deserialize, Serialize};
use std::cell::RefCell;
use std::sync::RwLock;
use tauri::{AppHandle, State};

use crate::db::Store;

const SPACE_HEADER: &str = "x-workspace";

static ACTIVE_SPACE: RwLock<Option<String>> = RwLock::new(None);

thread_local! {
    static SPACE_OVERRIDE: RefCell<Option<Option<String>>> = const { RefCell::new(None) };
}

pub fn in_space<T>(team_id: Option<String>, run: impl FnOnce() -> T) -> T {
    SPACE_OVERRIDE.with(|space| *space.borrow_mut() = Some(team_id));
    let result = run();
    SPACE_OVERRIDE.with(|space| *space.borrow_mut() = None);
    result
}

#[derive(Serialize, Deserialize)]
pub struct CloudSpace {
    pub id: String,
    pub name: String,
    pub role: String,
    pub member_count: i64,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub icon: Option<String>,
    #[serde(default)]
    pub color: Option<String>,
}

fn active_space() -> Option<String> {
    ACTIVE_SPACE.read().ok().and_then(|space| space.clone())
}

pub fn set_active_space(team_id: Option<String>) {
    if let Ok(mut space) = ACTIVE_SPACE.write() {
        *space = team_id;
    }
}

pub fn with_space_header(request: ureq::Request) -> ureq::Request {
    let space = SPACE_OVERRIDE.with(|space| space.borrow().clone()).unwrap_or_else(active_space);
    match space {
        Some(team_id) => request.set(SPACE_HEADER, &team_id),
        None => request,
    }
}

pub fn add_space_header(
    request: ureq::Request,
    next: ureq::MiddlewareNext,
) -> Result<ureq::Response, ureq::Error> {
    next.handle(with_space_header(request))
}

#[tauri::command(async)]
pub fn cloud_list_spaces(app: AppHandle, store: State<'_, Store>) -> Result<Vec<CloudSpace>, String> {
    let (server_url, token) = crate::cloud::credentials(&app, &store)?;
    crate::cloud::sync::list_spaces(&server_url, &token)
}

#[tauri::command]
pub fn cloud_set_space(team_id: Option<String>) {
    set_active_space(team_id);
}
