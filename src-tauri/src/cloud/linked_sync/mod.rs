pub mod background;
pub mod commands;
mod folder_watcher;
mod linked_items;
pub mod locks;

use tauri::{AppHandle, Manager};

use crate::db::Store;
use crate::cloud::sync::{self, LocalDeletions, SyncReport};
use locks::SyncLocks;

pub fn sync_project(app: &AppHandle, project: &str, local_deletions: LocalDeletions) -> Result<SyncReport, String> {
    let store = app.state::<Store>();
    app.state::<SyncLocks>().run(project, || {
        let (server_url, token) = crate::cloud::credentials(app, &store)?;
        let (folder, mut meta) = crate::drive::workspace::load_project(app, &store, project)?;

        let mut report = sync::pull_project(&server_url, &token, &store, project, &folder, &mut meta)?;
        if !report.conflicts.is_empty() {
            return Ok(report);
        }

        let pushed = sync::push_project(&server_url, &token, &store, project, &folder, &mut meta, local_deletions)?;
        report.pushed = pushed.pushed;
        report.deleted_remote = pushed.deleted_remote;
        report.conflicts = pushed.conflicts;
        Ok(report)
    })
}

pub fn sync_document(app: &AppHandle, path: &str) -> Result<SyncReport, String> {
    let store = app.state::<Store>();
    app.state::<SyncLocks>().run(path, || {
        let (server_url, token) = crate::cloud::credentials(app, &store)?;
        sync::sync_document(&server_url, &token, app, &store, path)
    })
}
