use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;

use serde::Serialize;
use tauri::{AppHandle, State};

use super::context::GitContext;
use super::import::{preview_import, ImportPreview};
use super::link_request::{apply_update, link_from_request, LinkRequest, LinkUpdate};
use super::local_files;
use super::locks::lock_project;
use super::pull::{pull_into_project, PullInput, PullOutcome, Resolution};
use super::push::push_project;
use super::remote::ssh::{self, ScannedHostKey};
use super::remote;
use super::repo_url::RepoUrl;
use super::storage::{GitLink, LinkView};
use super::sync_plan::{as_list, local_changes, remote_changes, Change};
use crate::db::Store;
use crate::join_path;
use crate::drive::workspace::{self, ProjectMeta};

const MAX_NAME_LENGTH: usize = 200;

#[derive(Serialize)]
pub struct ChangesView {
    pub link: LinkView,
    pub head: String,
    pub behind: bool,
    pub local: Vec<Change>,
    pub remote: Vec<Change>,
    pub conflicts: Vec<String>,
}

#[derive(Serialize)]
pub struct PullResponse {
    pub link: LinkView,
    #[serde(flatten)]
    pub outcome: PullOutcome,
}

#[derive(Serialize)]
pub struct PushResponse {
    pub link: LinkView,
    pub commit: String,
    pub pushed: Vec<String>,
}

fn project_dir(app: &AppHandle, store: &Store, path: &str) -> Result<PathBuf, String> {
    let directory = workspace::workspace_path(app, store, path)?;
    if !directory.is_dir() || !workspace::is_project_dir(&directory) {
        return Err("Only projects can be linked to a Git repository".to_string());
    }
    Ok(directory)
}

fn require_link(store: &Store, path: &str) -> Result<GitLink, String> {
    store
        .git_link(path)?
        .ok_or_else(|| "This project is not linked to a Git repository".to_string())
}

fn clean_name(name: &str) -> Result<String, String> {
    let name = name.trim();
    let has_bad_character = name.chars().any(|character| matches!(character, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|'));
    if name.is_empty() || name.chars().count() > MAX_NAME_LENGTH || has_bad_character {
        return Err("Give the project a name of up to 200 characters without / \\ : * ? \" < > or |".to_string());
    }
    Ok(name.to_string())
}

fn link_and_import(store: &Store, project_dir: &std::path::Path, link: &GitLink, context: &GitContext, replace_project_files: bool) -> Result<(), String> {
    let repo = link.remote(context);
    let local = local_files::load(project_dir, &link.rules())?;
    let (preview, entries) = preview_import(&local, link, &repo, replace_project_files)?;
    store.save_git_link(link)?;
    let result = pull_into_project(PullInput {
        store,
        project_dir,
        link,
        repo: &repo,
        head: &preview.commit,
        entries,
        local,
        snapshot: HashMap::new(),
        resolution: Resolution::KeepRepository,
        remove_local_only: replace_project_files,
    });
    if let Err(error) = result {
        let _ = store.delete_git_link(&link.project_path);
        return Err(error);
    }
    Ok(())
}

#[tauri::command(async)]
pub fn git_scan_host_key(repo_url: String, use_app_key: bool) -> Result<ScannedHostKey, String> {
    ssh::scan_host_key(&RepoUrl::parse_any(&repo_url)?, use_app_key)
}

#[tauri::command(async)]
pub fn git_link_status(app: AppHandle, store: State<'_, Store>, path: String) -> Result<Option<LinkView>, String> {
    let context = GitContext::load(&app, &store)?;
    Ok(store.git_link(&path)?.map(|link| link.view(&context)))
}

#[tauri::command]
pub fn git_linked_projects(store: State<'_, Store>) -> Result<Vec<String>, String> {
    store.git_linked_paths()
}

#[tauri::command(async)]
pub fn git_preview_link(app: AppHandle, store: State<'_, Store>, path: String, request: LinkRequest) -> Result<ImportPreview, String> {
    let directory = project_dir(&app, &store, &path)?;
    let context = GitContext::load(&app, &store)?;
    let link = link_from_request(&path, &request, &context)?;
    let _lock = lock_project(&path)?;
    let local = local_files::load(&directory, &link.rules())?;
    let (preview, _) = preview_import(&local, &link, &link.remote(&context), request.replace_project_files.unwrap_or(true))?;
    Ok(preview)
}

#[tauri::command(async)]
pub fn git_create_link(app: AppHandle, store: State<'_, Store>, path: String, request: LinkRequest) -> Result<LinkView, String> {
    let directory = project_dir(&app, &store, &path)?;
    let context = GitContext::load(&app, &store)?;
    let link = link_from_request(&path, &request, &context)?;
    let _lock = lock_project(&path)?;
    if store.git_link(&path)?.is_some() {
        return Err("This project is already linked to a Git repository".to_string());
    }
    link_and_import(&store, &directory, &link, &context, request.replace_project_files.unwrap_or(true))?;
    Ok(require_link(&store, &path)?.view(&context))
}

#[tauri::command]
pub fn git_update_link(app: AppHandle, store: State<'_, Store>, path: String, update: LinkUpdate) -> Result<LinkView, String> {
    let _lock = lock_project(&path)?;
    let context = GitContext::load(&app, &store)?;
    let mut link = require_link(&store, &path)?;
    apply_update(&mut link, &update, &context)?;
    store.save_git_link(&link)?;
    Ok(link.view(&context))
}

#[tauri::command]
pub fn git_delete_link(store: State<'_, Store>, path: String) -> Result<(), String> {
    let _lock = lock_project(&path)?;
    store.delete_git_link(&path)
}

#[tauri::command(async)]
pub fn git_changes(app: AppHandle, store: State<'_, Store>, path: String) -> Result<ChangesView, String> {
    let directory = project_dir(&app, &store, &path)?;
    let context = GitContext::load(&app, &store)?;
    let link = require_link(&store, &path)?;
    let _lock = lock_project(&path)?;

    let repo = link.remote(&context);
    let rules = link.rules();
    let head = remote::head(&repo)?;
    let behind = link.base_commit.as_deref() != Some(head.as_str());
    let saved = store.git_snapshot(&path)?;
    let local_changed = local_changes(&local_files::load(&directory, &rules)?, &saved, &rules);
    let remote_changed = if behind {
        remote_changes(&remote::list_files(&repo, &head)?, &saved, &rules)
    } else {
        BTreeMap::new()
    };
    let conflicts = local_changed.keys().filter(|path| remote_changed.contains_key(*path)).cloned().collect();

    Ok(ChangesView {
        link: link.view(&context),
        head,
        behind,
        local: as_list(&local_changed),
        remote: as_list(&remote_changed),
        conflicts,
    })
}

#[tauri::command(async)]
pub fn git_pull(app: AppHandle, store: State<'_, Store>, path: String, resolution: Option<Resolution>) -> Result<PullResponse, String> {
    let directory = project_dir(&app, &store, &path)?;
    let context = GitContext::load(&app, &store)?;
    let link = require_link(&store, &path)?;
    let _lock = lock_project(&path)?;

    let repo = link.remote(&context);
    let head = remote::head(&repo)?;
    if link.base_commit.as_deref() == Some(head.as_str()) {
        let outcome = PullOutcome { applied: true, ..PullOutcome::default() };
        return Ok(PullResponse { link: link.view(&context), outcome });
    }

    let rules = link.rules();
    let outcome = pull_into_project(PullInput {
        store: &store,
        project_dir: &directory,
        link: &link,
        repo: &repo,
        head: &head,
        entries: remote::list_files(&repo, &head)?,
        local: local_files::load(&directory, &rules)?,
        snapshot: store.git_snapshot(&path)?,
        resolution: resolution.unwrap_or_default(),
        remove_local_only: false,
    })?;

    Ok(PullResponse { link: require_link(&store, &path)?.view(&context), outcome })
}

#[tauri::command(async)]
pub fn git_push(app: AppHandle, store: State<'_, Store>, path: String, message: String, paths: Option<Vec<String>>) -> Result<PushResponse, String> {
    let directory = project_dir(&app, &store, &path)?;
    let context = GitContext::load(&app, &store)?;
    let link = require_link(&store, &path)?;
    let _lock = lock_project(&path)?;

    let outcome = push_project(&store, &directory, &link, &link.remote(&context), &message, paths)?;
    Ok(PushResponse {
        link: require_link(&store, &path)?.view(&context),
        commit: outcome.commit,
        pushed: outcome.pushed,
    })
}

#[tauri::command(async)]
pub fn git_preview_import(app: AppHandle, store: State<'_, Store>, request: LinkRequest) -> Result<ImportPreview, String> {
    let context = GitContext::load(&app, &store)?;
    let link = link_from_request("", &request, &context)?;
    let (preview, _) = preview_import(&HashMap::new(), &link, &link.remote(&context), true)?;
    Ok(preview)
}

#[tauri::command(async)]
pub fn git_import_project(app: AppHandle, store: State<'_, Store>, parent: String, name: String, request: LinkRequest) -> Result<String, String> {
    let name = clean_name(&name)?;
    let path = join_path(&parent, &name);
    let directory = workspace::workspace_path(&app, &store, &path)?;
    if directory.exists() {
        return Err(format!("'{name}' already exists"));
    }
    let context = GitContext::load(&app, &store)?;
    let link = link_from_request(&path, &request, &context)?;
    let _lock = lock_project(&path)?;

    std::fs::create_dir_all(&directory).map_err(|error| error.to_string())?;
    let created = workspace::ensure_project_marker(&directory)
        .and_then(|_| store.save_meta(&path, &ProjectMeta::default()))
        .and_then(|_| link_and_import(&store, &directory, &link, &context, true));
    if let Err(error) = created {
        let _ = std::fs::remove_dir_all(&directory);
        let _ = store.forget_project(&path);
        return Err(error);
    }
    Ok(path)
}
