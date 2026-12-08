mod assets;
mod citations;
mod cloud_library;
mod cloud_sharing;
mod commands;
mod compile_cache;
mod compiler;
mod db;
mod diagnostics;
mod find_in_files;
mod fonts;
mod git;
mod latex;
mod linked_sync;
mod live;
mod local_packages;
mod lsp;
mod page_marks;
mod page_text;
mod pandoc;
mod preview_caret;
mod preview_sync;
mod quick_capture;
mod review;
mod search;
mod server_packages;
mod shortcuts;
mod sidecar;
mod spaces;
mod speaker_notes;
mod sync;
mod target_entries;
mod tectonic;
mod templates;
mod thumbnails;
mod tray;
mod viewer;
mod workspace;
mod world;
mod ws;
mod zip_import;

use std::path::PathBuf;
use tauri::{AppHandle, Manager};

use db::Store;
use linked_sync::background::BackgroundSync;
use linked_sync::locks::SyncLocks;
use live::LiveState;
use lsp::LspState;
use workspace::{ProjectMeta, load_settings, workspace_path};
use ws::WsState;

fn cloud_credentials(app: &AppHandle, store: &Store) -> Result<(String, String), String> {
    let settings = load_settings(app, store)?;
    let token = settings.device_token.ok_or("Not signed in to Typserif")?;
    Ok((settings.server_url, token))
}

fn load_project(
    app: &AppHandle,
    store: &Store,
    project: &str,
) -> Result<(PathBuf, ProjectMeta), String> {
    let dir = workspace_path(app, store, project)?;
    if !dir.is_dir() {
        return Err(format!("Project '{}' not found", project));
    }
    Ok((dir, store.meta(project)?))
}

pub(crate) fn join_path(parent: &str, name: &str) -> String {
    if parent.is_empty() {
        name.to_string()
    } else {
        format!("{}/{}", parent.trim_end_matches('/'), name)
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let mut builder = tauri::Builder::default();
    if !cfg!(debug_assertions) {
        builder = builder.plugin(tauri_plugin_single_instance::init(|app, _arguments, _folder| tray::show_main_window(app)));
    }
    builder
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            Some(vec![tray::HIDDEN_ARGUMENT]),
        ))
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(quick_capture::plugin())
        .setup(|app| {
            let store = Store::open(&app.handle())?;
            let settings = load_settings(app.handle(), &store)?;
            app.manage(store);
            server_packages::connect(app.handle());
            tectonic::connect(app.handle());
            app.state::<BackgroundSync>().set_enabled(app.handle(), settings.background_sync);
            tray::start(app.handle(), settings.keep_in_tray);
            quick_capture::start(app.handle(), settings.quick_capture);
            compile_cache::spawn_eviction()?;
            let handle = app.handle().clone();
            std::thread::spawn(move || git::context::remove_unused_caches(&handle));
            Ok(())
        })
        .manage(LspState::default())
        .manage(LiveState::default())
        .manage(WsState::default())
        .manage(SyncLocks::default())
        .manage(BackgroundSync::default())
        .manage(tray::TrayState::default())
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                if window.label() == "main" && tray::hides_on_close(window.app_handle()) {
                    api.prevent_close();
                    let _ = window.hide();
                }
            }
            if window.label() == "main" && matches!(event, tauri::WindowEvent::Destroyed) {
                if let Some(state) = window.app_handle().try_state::<LspState>() {
                    state.stop();
                }
                if let Some(preview) = window.app_handle().get_webview_window("preview") {
                    let _ = preview.close();
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::settings::app_info,
            commands::settings::get_settings,
            commands::settings::update_settings,
            tectonic::commands::latex_engine_status,
            tectonic::commands::install_latex_engine,
            tectonic::commands::remove_latex_engine,
            tray::system_options,
            tray::set_keep_in_tray,
            tray::set_launch_at_login,
            quick_capture::set_quick_capture,
            quick_capture::quick_capture_enabled,
            quick_capture::save_quick_note,
            commands::entries::browse_workspace,
            commands::entries::create_folder_entry,
            commands::entries::create_document_entry,
            commands::entries::create_project_entry,
            zip_import::import_zip_project,
            zip_import::dropped::import_dropped,
            search::search_entries,
            search::search_text,
            find_in_files::find_in_files,
            commands::entries::rename_entry,
            commands::entries::move_entry,
            commands::entries::duplicate_entry,
            commands::entries::absolute_path,
            commands::entries::delete_entry,
            commands::entries::upload_entry,
            commands::targets::target_info,
            commands::targets::read_target_file,
            commands::targets::write_target_file,
            commands::targets::write_target_bytes,
            commands::targets::merge_texts,
            commands::targets::set_target_entrypoint,
            target_entries::rename_target_entry,
            target_entries::delete_target_entries,
            templates::index::list_templates,
            templates::create::create_from_template,
            templates::server::list_server_templates,
            templates::server::server_template_thumbnail,
            server_packages::list_server_packages,
            server_packages::publish_server_package,
            local_packages::local_package_info,
            local_packages::install_local_package,
            local_packages::remove_local_package,
            local_packages::listing::list_local_packages,
            local_packages::listing::local_packages_folder,
            git::account_commands::git_accounts,
            git::account_commands::git_connect,
            git::account_commands::git_disconnect,
            git::commands::git_scan_host_key,
            git::ssh_key::git_ssh_key,
            git::ssh_key::git_create_ssh_key,
            git::ssh_key::git_delete_ssh_key,
            git::commands::git_link_status,
            git::commands::git_linked_projects,
            git::commands::git_preview_link,
            git::commands::git_create_link,
            git::commands::git_update_link,
            git::commands::git_delete_link,
            git::commands::git_changes,
            git::commands::git_pull,
            git::commands::git_push,
            git::commands::git_preview_import,
            git::commands::git_import_project,
            citations::commands::citation_lookup,
            citations::commands::citation_files,
            citations::commands::citation_add,
            citations::commands::zotero_status,
            citations::commands::zotero_connect,
            citations::commands::zotero_disconnect,
            citations::commands::zotero_libraries,
            citations::commands::zotero_collections,
            citations::commands::citation_syncs,
            citations::commands::citation_sync_create,
            citations::commands::citation_sync_run,
            citations::commands::citation_sync_delete,
            live::commands::live_open,
            live::commands::live_compile,
            live::commands::live_close,
            live::commands::live_cursor,
            live::commands::live_click,
            live::commands::live_caret,
            live::commands::live_marks,
            commands::targets::export_target,
            commands::entries::set_folder_color,
            shortcuts::list_shortcuts,
            shortcuts::add_shortcut,
            shortcuts::remove_shortcut,
            viewer::read_pdf,
            spaces::cloud_list_spaces,
            spaces::cloud_set_space,
            commands::resources::pandoc_version,
            commands::resources::pandoc_import,
            commands::targets::render_target_png,
            commands::resources::thumbnail,
            commands::resources::read_image,
            commands::resources::clear_thumbnails,
            commands::resources::get_cloud_cache,
            commands::resources::save_cloud_cache,
            commands::resources::list_assets,
            commands::resources::list_resources,
            commands::resources::list_font_families,
            commands::resources::import_assets,
            commands::resources::delete_asset,
            commands::resources::import_into_target,
            commands::resources::import_into_folder,
            commands::language_server::lsp_start,
            commands::language_server::lsp_send,
            commands::language_server::lsp_stop,
            commands::language_server::lsp_running,
            commands::account::cloud_check_compatibility,
            commands::account::cloud_login,
            commands::account::cloud_logout,
            commands::account::cloud_account,
            commands::account::cloud_ws_start,
            commands::account::cloud_ws_stop,
            commands::account::cloud_ws_status,
            commands::cloud_drive::cloud_list_projects,
            commands::cloud_drive::cloud_list_folders,
            commands::cloud_drive::cloud_create_folder,
            commands::cloud_drive::cloud_rename_folder,
            commands::cloud_drive::cloud_move_folder,
            commands::cloud_drive::cloud_delete_folder,
            commands::cloud_drive::cloud_set_folder_color,
            commands::cloud_drive::cloud_move_project,
            commands::cloud_drive::cloud_move_document,
            commands::cloud_drive::cloud_list_documents,
            commands::cloud_drive::cloud_list_shared,
            commands::cloud_drive::cloud_list_files,
            commands::cloud_drive::cloud_download_file,
            commands::cloud_drive::cloud_delete_file,
            commands::cloud_drive::cloud_upload_file,
            commands::cloud_drive::cloud_rename_file,
            commands::cloud_drive::cloud_move_file,
            commands::cloud_links::cloud_download_document,
            commands::cloud_drive::cloud_delete_document,
            linked_sync::commands::cloud_sync_document,
            commands::cloud_links::cloud_review_request,
            cloud_library::cloud_stars,
            cloud_library::cloud_set_star,
            cloud_library::cloud_trash,
            cloud_library::cloud_restore_trash_entry,
            cloud_library::cloud_delete_trash_entry,
            cloud_library::cloud_empty_trash,
            cloud_library::cloud_search_text,
            cloud_library::cloud_storage,
            cloud_library::cloud_themes,
            cloud_sharing::cloud_share_info,
            cloud_sharing::cloud_collaborators,
            cloud_sharing::cloud_invite,
            cloud_sharing::cloud_remove_collaborator,
            cloud_sharing::cloud_link_status,
            cloud_sharing::cloud_save_link,
            commands::account::cloud_sign_in_url,
            commands::cloud_links::cloud_user_avatar,
            commands::cloud_links::cloud_room_id,
            linked_sync::commands::cloud_resolve_document,
            commands::cloud_links::cloud_document_link,
            commands::cloud_links::cloud_linked_documents,
            commands::cloud_links::cloud_linked_projects,
            commands::cloud_links::cloud_unlink_document,
            commands::cloud_links::cloud_create_document,
            commands::cloud_links::cloud_create_project,
            commands::cloud_links::cloud_new_document,
            commands::cloud_links::cloud_delete_project,
            commands::cloud_links::cloud_clone_project,
            linked_sync::commands::cloud_link_project,
            commands::cloud_links::cloud_unlink_project,
            linked_sync::commands::cloud_set_open_item,
            linked_sync::commands::cloud_push,
            linked_sync::commands::cloud_pull,
            linked_sync::commands::cloud_sync,
            linked_sync::commands::cloud_resolve_conflicts,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
