use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;
use std::collections::HashMap;
use std::sync::Mutex;
use tauri::{AppHandle, Manager};

use crate::drive::shortcuts::Shortcut;
use crate::drive::workspace::{ProjectMeta, Settings};

pub struct Store {
    connection: Mutex<Connection>,
}

#[derive(Serialize, Clone)]
pub struct DocumentLink {
    pub document_id: String,
    pub base_hash: String,
    pub role: String,
    pub base_content: String,
    pub synced_at: Option<String>,
}

const MAX_PREVIEWS: i64 = 30;

const SCHEMA: [&str; 18] = [
    "CREATE TABLE IF NOT EXISTS settings (
        key TEXT PRIMARY KEY,
        value TEXT NOT NULL
    )",
    "CREATE TABLE IF NOT EXISTS projects (
        path TEXT PRIMARY KEY,
        entrypoint TEXT NOT NULL DEFAULT 'main.typ',
        cloud_project_id TEXT,
        last_synced_at TEXT
    )",
    "CREATE TABLE IF NOT EXISTS base_files (
        project_path TEXT NOT NULL,
        file_path TEXT NOT NULL,
        hash TEXT NOT NULL,
        content BLOB,
        PRIMARY KEY (project_path, file_path)
    )",
    "CREATE TABLE IF NOT EXISTS document_links (
        path TEXT PRIMARY KEY,
        document_id TEXT NOT NULL,
        base_hash TEXT NOT NULL,
        role TEXT NOT NULL,
        base_content TEXT,
        synced_at TEXT
    )",
    "CREATE TABLE IF NOT EXISTS thumbnails (
        path TEXT PRIMARY KEY,
        kind TEXT NOT NULL,
        data TEXT NOT NULL,
        source_modified INTEGER NOT NULL
    )",
    "CREATE TABLE IF NOT EXISTS previews (
        path TEXT NOT NULL,
        entrypoint TEXT NOT NULL,
        content TEXT NOT NULL,
        saved_at INTEGER NOT NULL,
        PRIMARY KEY (path, entrypoint)
    )",
    "CREATE TABLE IF NOT EXISTS cloud_cache (
        key TEXT PRIMARY KEY,
        payload TEXT NOT NULL,
        cached_at TEXT NOT NULL
    )",
    "CREATE TABLE IF NOT EXISTS folder_colors (
        path TEXT PRIMARY KEY,
        color TEXT NOT NULL
    )",
    "CREATE TABLE IF NOT EXISTS shortcuts (
        id TEXT PRIMARY KEY,
        name TEXT NOT NULL,
        path TEXT NOT NULL,
        created_at TEXT NOT NULL
    )",
    "CREATE TABLE IF NOT EXISTS citation_syncs (
        id TEXT PRIMARY KEY,
        target_path TEXT NOT NULL,
        library_id TEXT NOT NULL,
        library_name TEXT NOT NULL,
        collection_key TEXT,
        collection_name TEXT,
        file_name TEXT NOT NULL,
        item_count INTEGER NOT NULL DEFAULT 0,
        last_synced_at TEXT,
        UNIQUE (target_path, file_name)
    )",
    "CREATE TABLE IF NOT EXISTS git_links (
        project_path TEXT PRIMARY KEY,
        repo_url TEXT NOT NULL,
        branch TEXT NOT NULL,
        folder TEXT NOT NULL DEFAULT '',
        token TEXT,
        uses_account INTEGER NOT NULL DEFAULT 0,
        excluded_paths TEXT,
        base_commit TEXT,
        last_synced_at TEXT
    )",
    "CREATE TABLE IF NOT EXISTS git_link_files (
        project_path TEXT NOT NULL,
        path TEXT NOT NULL,
        blob_sha TEXT NOT NULL,
        content_hash TEXT NOT NULL,
        PRIMARY KEY (project_path, path)
    )",
    "CREATE TABLE IF NOT EXISTS reference_items (
        id TEXT PRIMARY KEY,
        citation_key TEXT NOT NULL,
        csl TEXT NOT NULL,
        source TEXT NOT NULL,
        updated_at TEXT
    )",
    "CREATE TABLE IF NOT EXISTS reference_collections (
        id TEXT PRIMARY KEY,
        name TEXT NOT NULL
    )",
    "CREATE TABLE IF NOT EXISTS reference_memberships (
        item_id TEXT NOT NULL,
        collection_id TEXT NOT NULL,
        PRIMARY KEY (item_id, collection_id)
    )",
    "CREATE TABLE IF NOT EXISTS mirror_items (
        account_key TEXT NOT NULL,
        space TEXT NOT NULL,
        kind TEXT NOT NULL,
        cloud_id TEXT NOT NULL,
        path TEXT NOT NULL,
        synced_path TEXT NOT NULL,
        name TEXT NOT NULL,
        folder_id TEXT,
        cloud_updated_at TEXT,
        local_modified INTEGER,
        PRIMARY KEY (account_key, space, kind, cloud_id)
    )",
    "CREATE TABLE IF NOT EXISTS device_tags (
        id TEXT PRIMARY KEY,
        name TEXT NOT NULL,
        color TEXT NOT NULL
    )",
    "CREATE TABLE IF NOT EXISTS device_tag_items (
        tag_id TEXT NOT NULL,
        path TEXT NOT NULL,
        PRIMARY KEY (tag_id, path)
    )",
];

const MIGRATIONS: [&str; 8] = [
    "ALTER TABLE document_links ADD COLUMN synced_at TEXT",
    "ALTER TABLE projects RENAME COLUMN space_id TO cloud_project_id",
    "ALTER TABLE git_links ADD COLUMN provider TEXT NOT NULL DEFAULT 'github'",
    "ALTER TABLE git_links ADD COLUMN username TEXT",
    "ALTER TABLE git_links ADD COLUMN host_key TEXT",
    "ALTER TABLE git_links ADD COLUMN use_app_key INTEGER NOT NULL DEFAULT 0",
    "ALTER TABLE projects ADD COLUMN account_key TEXT",
    "ALTER TABLE document_links ADD COLUMN account_key TEXT",
];

fn visible(account_key: &Option<String>) -> bool {
    match (account_key, crate::accounts::saved::active_key()) {
        (Some(owner), Some(active)) => *owner == active,
        _ => true,
    }
}

impl Store {
    pub fn open(app: &AppHandle) -> Result<Self, String> {
        let dir = app
            .path()
            .app_data_dir()
            .map_err(|e| format!("Cannot resolve data directory: {}", e))?;
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;

        let connection =
            Connection::open(dir.join("typst-desktop.db")).map_err(|e| e.to_string())?;

        connection
            .pragma_update_and_check(None, "journal_mode", "WAL", |_| Ok(()))
            .map_err(|e| e.to_string())?;
        connection
            .pragma_update(None, "foreign_keys", "ON")
            .map_err(|e| e.to_string())?;

        for statement in SCHEMA {
            connection.execute(statement, []).map_err(|e| e.to_string())?;
        }

        for statement in MIGRATIONS {
            let _ = connection.execute(statement, []);
        }

        Ok(Store {
            connection: Mutex::new(connection),
        })
    }

    pub(crate) fn with<T>(&self, run: impl FnOnce(&Connection) -> rusqlite::Result<T>) -> Result<T, String> {
        let connection = self
            .connection
            .lock()
            .map_err(|_| "Local database lock poisoned".to_string())?;
        run(&connection).map_err(|e| e.to_string())
    }

    pub fn settings(&self) -> Result<Option<Settings>, String> {
        let raw: Option<String> = self.with(|connection| {
            connection
                .query_row(
                    "SELECT value FROM settings WHERE key = 'settings'",
                    [],
                    |row| row.get(0),
                )
                .optional()
        })?;

        match raw {
            Some(raw) => serde_json::from_str(&raw)
                .map(Some)
                .map_err(|e| format!("Stored settings are invalid: {}", e)),
            None => Ok(None),
        }
    }

    pub fn save_settings(&self, settings: &Settings) -> Result<(), String> {
        let raw = serde_json::to_string(settings).map_err(|e| e.to_string())?;
        self.with(|connection| {
            connection.execute(
                "INSERT INTO settings (key, value) VALUES ('settings', ?1)
                 ON CONFLICT(key) DO UPDATE SET value = excluded.value",
                params![raw],
            )
        })?;
        Ok(())
    }

    pub fn meta(&self, project: &str) -> Result<ProjectMeta, String> {
        let row: Option<(String, Option<String>, Option<String>, Option<String>)> = self.with(|connection| {
            connection
                .query_row(
                    "SELECT entrypoint, cloud_project_id, last_synced_at, account_key FROM projects WHERE path = ?1",
                    params![project],
                    |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
                )
                .optional()
        })?;

        let Some((entrypoint, cloud_project_id, last_synced_at, account_key)) = row else {
            return Ok(ProjectMeta::default());
        };
        let (cloud_project_id, last_synced_at) = if visible(&account_key) { (cloud_project_id, last_synced_at) } else { (None, None) };

        let base_hashes = self.with(|connection| {
            let mut statement = connection
                .prepare("SELECT file_path, hash FROM base_files WHERE project_path = ?1")?;
            let rows = statement.query_map(params![project], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            })?;

            let mut map = HashMap::new();
            for row in rows {
                let (path, hash) = row?;
                map.insert(path, hash);
            }
            Ok(map)
        })?;

        Ok(ProjectMeta {
            entrypoint,
            cloud_project_id,
            last_synced_at,
            base_hashes,
        })
    }

    fn belongs_to_other_account(&self, connection: &rusqlite::Connection, project: &str, active: Option<&str>) -> rusqlite::Result<bool> {
        let owner: Option<Option<String>> = connection
            .query_row("SELECT account_key FROM projects WHERE path = ?1", params![project], |row| row.get(0))
            .optional()?;
        Ok(match (owner.flatten(), active) {
            (Some(owner), Some(active)) => owner != active,
            _ => false,
        })
    }

    pub fn move_tracked_paths(&self, from: &str, to: &str) -> Result<(), String> {
        const MOVES: [&str; 8] = [
            "UPDATE projects SET path = ?2 || substr(path, length(?1) + 1) WHERE path = ?1 OR substr(path, 1, length(?1) + 1) = ?1 || '/'",
            "UPDATE base_files SET project_path = ?2 || substr(project_path, length(?1) + 1) WHERE project_path = ?1 OR substr(project_path, 1, length(?1) + 1) = ?1 || '/'",
            "UPDATE citation_syncs SET target_path = ?2 || substr(target_path, length(?1) + 1) WHERE target_path = ?1 OR substr(target_path, 1, length(?1) + 1) = ?1 || '/'",
            "UPDATE git_links SET project_path = ?2 || substr(project_path, length(?1) + 1) WHERE project_path = ?1 OR substr(project_path, 1, length(?1) + 1) = ?1 || '/'",
            "UPDATE git_link_files SET project_path = ?2 || substr(project_path, length(?1) + 1) WHERE project_path = ?1 OR substr(project_path, 1, length(?1) + 1) = ?1 || '/'",
            "UPDATE document_links SET path = ?2 || substr(path, length(?1) + 1) WHERE path = ?1 OR substr(path, 1, length(?1) + 1) = ?1 || '/'",
            "UPDATE mirror_items SET path = ?2 || substr(path, length(?1) + 1) WHERE path = ?1 OR substr(path, 1, length(?1) + 1) = ?1 || '/'",
            "UPDATE device_tag_items SET path = ?2 || substr(path, length(?1) + 1) WHERE path = ?1 OR substr(path, 1, length(?1) + 1) = ?1 || '/'",
        ];
        self.with(|connection| {
            for statement in MOVES {
                connection.execute(statement, params![from, to])?;
            }
            Ok(())
        })
    }

    pub fn forget_tracked_paths(&self, path: &str) -> Result<(), String> {
        const FORGETS: [&str; 3] = [
            "DELETE FROM projects WHERE path = ?1 OR substr(path, 1, length(?1) + 1) = ?1 || '/'",
            "DELETE FROM base_files WHERE project_path = ?1 OR substr(project_path, 1, length(?1) + 1) = ?1 || '/'",
            "DELETE FROM document_links WHERE path = ?1 OR substr(path, 1, length(?1) + 1) = ?1 || '/'",
        ];
        self.with(|connection| {
            for statement in FORGETS {
                connection.execute(statement, params![path])?;
            }
            Ok(())
        })
    }

    pub fn linked_to_any_account(&self, path: &str) -> Result<bool, String> {
        let found: Option<i64> = self.with(|connection| {
            connection
                .query_row(
                    "SELECT 1 FROM document_links WHERE path = ?1
                     UNION SELECT 1 FROM projects WHERE path = ?1 AND cloud_project_id IS NOT NULL",
                    params![path],
                    |row| row.get(0),
                )
                .optional()
        })?;
        Ok(found.is_some())
    }

    pub fn claim_unowned_links(&self, account_key: &str) -> Result<(), String> {
        self.with(|connection| {
            connection.execute(
                "UPDATE projects SET account_key = ?1 WHERE account_key IS NULL AND cloud_project_id IS NOT NULL",
                params![account_key],
            )?;
            connection.execute("UPDATE document_links SET account_key = ?1 WHERE account_key IS NULL", params![account_key])?;
            Ok(())
        })
    }

    pub fn has_project(&self, project: &str) -> Result<bool, String> {
        let found: Option<i64> = self.with(|connection| {
            connection
                .query_row(
                    "SELECT 1 FROM projects WHERE path = ?1",
                    params![project],
                    |row| row.get(0),
                )
                .optional()
        })?;
        Ok(found.is_some())
    }

    pub fn save_meta(&self, project: &str, meta: &ProjectMeta) -> Result<(), String> {
        self.with(|connection| {
            let active = crate::accounts::saved::active_key();
            let owner = meta.cloud_project_id.as_ref().and(active.clone());
            connection.execute(
                "INSERT INTO projects (path, entrypoint, cloud_project_id, last_synced_at, account_key)
                 VALUES (?1, ?2, ?3, ?4, ?5)
                 ON CONFLICT(path) DO UPDATE SET
                   entrypoint = excluded.entrypoint,
                   cloud_project_id = CASE WHEN ?6 THEN projects.cloud_project_id ELSE excluded.cloud_project_id END,
                   last_synced_at = CASE WHEN ?6 THEN projects.last_synced_at ELSE excluded.last_synced_at END,
                   account_key = CASE WHEN ?6 THEN projects.account_key ELSE excluded.account_key END",
                params![
                    project,
                    meta.entrypoint,
                    meta.cloud_project_id,
                    meta.last_synced_at,
                    owner,
                    meta.cloud_project_id.is_none() && self.belongs_to_other_account(connection, project, active.as_deref())?
                ],
            )?;

            let mut keep: Vec<String> = Vec::new();
            for (file, hash) in &meta.base_hashes {
                connection.execute(
                    "INSERT INTO base_files (project_path, file_path, hash)
                     VALUES (?1, ?2, ?3)
                     ON CONFLICT(project_path, file_path) DO UPDATE SET hash = excluded.hash",
                    params![project, file, hash],
                )?;
                keep.push(file.clone());
            }

            let mut statement = connection
                .prepare("SELECT file_path FROM base_files WHERE project_path = ?1")?;
            let existing: Vec<String> = statement
                .query_map(params![project], |row| row.get::<_, String>(0))?
                .collect::<rusqlite::Result<Vec<String>>>()?;

            for file in existing {
                if !keep.contains(&file) {
                    connection.execute(
                        "DELETE FROM base_files WHERE project_path = ?1 AND file_path = ?2",
                        params![project, file],
                    )?;
                }
            }

            Ok(())
        })
    }

    pub fn forget_project(&self, project: &str) -> Result<(), String> {
        self.with(|connection| {
            connection.execute(
                "DELETE FROM base_files WHERE project_path = ?1",
                params![project],
            )?;
            connection.execute("DELETE FROM projects WHERE path = ?1", params![project])?;
            connection.execute("DELETE FROM citation_syncs WHERE target_path = ?1", params![project])?;
            connection.execute("DELETE FROM git_link_files WHERE project_path = ?1", params![project])?;
            connection.execute("DELETE FROM git_links WHERE project_path = ?1", params![project])?;
            Ok(())
        })
    }

    pub fn rename_project(&self, from: &str, to: &str) -> Result<(), String> {
        self.with(|connection| {
            connection.execute(
                "UPDATE projects SET path = ?2 WHERE path = ?1",
                params![from, to],
            )?;
            connection.execute(
                "UPDATE base_files SET project_path = ?2 WHERE project_path = ?1",
                params![from, to],
            )?;
            connection.execute(
                "UPDATE citation_syncs SET target_path = ?2 WHERE target_path = ?1",
                params![from, to],
            )?;
            connection.execute(
                "UPDATE git_links SET project_path = ?2 WHERE project_path = ?1",
                params![from, to],
            )?;
            connection.execute(
                "UPDATE git_link_files SET project_path = ?2 WHERE project_path = ?1",
                params![from, to],
            )?;
            Ok(())
        })
    }

    pub fn base_snapshot(&self, project: &str, file: &str) -> Result<Option<Vec<u8>>, String> {
        self.with(|connection| {
            connection
                .query_row(
                    "SELECT content FROM base_files WHERE project_path = ?1 AND file_path = ?2",
                    params![project, file],
                    |row| row.get::<_, Option<Vec<u8>>>(0),
                )
                .optional()
                .map(|value| value.flatten())
        })
    }

    pub fn save_base_snapshot(
        &self,
        project: &str,
        file: &str,
        hash: &str,
        content: &[u8],
    ) -> Result<(), String> {
        self.with(|connection| {
            connection.execute(
                "INSERT INTO base_files (project_path, file_path, hash, content)
                 VALUES (?1, ?2, ?3, ?4)
                 ON CONFLICT(project_path, file_path) DO UPDATE SET
                   hash = excluded.hash,
                   content = excluded.content",
                params![project, file, hash, content],
            )?;
            Ok(())
        })
    }

    pub fn save_document_link(
        &self,
        path: &str,
        document_id: &str,
        base_hash: &str,
        role: &str,
        base_content: &str,
    ) -> Result<(), String> {
        self.with(|connection| {
            connection.execute(
                "INSERT INTO document_links
                   (path, document_id, base_hash, role, base_content, synced_at, account_key)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
                 ON CONFLICT(path) DO UPDATE SET
                   document_id = excluded.document_id,
                   base_hash = excluded.base_hash,
                   role = excluded.role,
                   base_content = excluded.base_content,
                   synced_at = excluded.synced_at,
                   account_key = excluded.account_key",
                params![
                    path,
                    document_id,
                    base_hash,
                    role,
                    base_content,
                    chrono::Utc::now().to_rfc3339(),
                    crate::accounts::saved::active_key()
                ],
            )?;
            Ok(())
        })
    }

    pub fn document_link(&self, path: &str) -> Result<Option<DocumentLink>, String> {
        self.with(|connection| {
            connection
                .query_row(
                    "SELECT document_id, base_hash, role, base_content, synced_at
                     FROM document_links WHERE path = ?1 AND (account_key IS NULL OR ?2 IS NULL OR account_key = ?2)",
                    params![path, crate::accounts::saved::active_key()],
                    |row| {
                        Ok(DocumentLink {
                            document_id: row.get(0)?,
                            base_hash: row.get(1)?,
                            role: row.get(2)?,
                            base_content: row.get::<_, Option<String>>(3)?.unwrap_or_default(),
                            synced_at: row.get(4)?,
                        })
                    },
                )
                .optional()
        })
    }

    pub fn all_cloud_project_links(&self) -> Result<Vec<(String, String, Option<String>)>, String> {
        self.with(|connection| {
            let mut statement = connection.prepare(
                "SELECT path, cloud_project_id, last_synced_at FROM projects
                 WHERE cloud_project_id IS NOT NULL AND (account_key IS NULL OR ?1 IS NULL OR account_key = ?1)",
            )?;
            let rows = statement.query_map(params![crate::accounts::saved::active_key()], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, Option<String>>(2)?,
                ))
            })?;
            rows.collect::<rusqlite::Result<Vec<_>>>()
        })
    }

    pub fn all_document_links(&self) -> Result<Vec<(String, String, Option<String>)>, String> {
        self.with(|connection| {
            let mut statement = connection
                .prepare("SELECT path, document_id, synced_at FROM document_links WHERE account_key IS NULL OR ?1 IS NULL OR account_key = ?1")?;
            let rows = statement.query_map(params![crate::accounts::saved::active_key()], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, Option<String>>(2)?,
                ))
            })?;
            rows.collect::<rusqlite::Result<Vec<_>>>()
        })
    }

    pub fn forget_document_link(&self, path: &str) -> Result<(), String> {
        self.with(|connection| {
            connection.execute("DELETE FROM document_links WHERE path = ?1", params![path])?;
            Ok(())
        })
    }

    pub fn thumbnail(&self, path: &str, modified: i64) -> Result<Option<(String, String)>, String> {
        self.with(|connection| {
            connection
                .query_row(
                    "SELECT kind, data FROM thumbnails
                     WHERE path = ?1 AND source_modified >= ?2",
                    params![path, modified],
                    |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?)),
                )
                .optional()
        })
    }

    pub fn save_thumbnail(
        &self,
        path: &str,
        kind: &str,
        data: &str,
        modified: i64,
    ) -> Result<(), String> {
        self.with(|connection| {
            connection.execute(
                "INSERT INTO thumbnails (path, kind, data, source_modified)
                 VALUES (?1, ?2, ?3, ?4)
                 ON CONFLICT(path) DO UPDATE SET
                   kind = excluded.kind,
                   data = excluded.data,
                   source_modified = excluded.source_modified",
                params![path, kind, data, modified],
            )?;
            Ok(())
        })
    }

    pub fn clear_thumbnails(&self) -> Result<(), String> {
        self.with(|connection| {
            connection.execute("DELETE FROM thumbnails", [])?;
            Ok(())
        })
    }

    pub fn preview(&self, path: &str, entrypoint: &str) -> Result<Option<String>, String> {
        self.with(|connection| {
            connection
                .query_row(
                    "SELECT content FROM previews WHERE path = ?1 AND entrypoint = ?2",
                    params![path, entrypoint],
                    |row| row.get(0),
                )
                .optional()
        })
    }

    pub fn save_preview(&self, path: &str, entrypoint: &str, content: &str) -> Result<(), String> {
        let saved_at = chrono::Utc::now().timestamp_millis();
        self.with(|connection| {
            connection.execute(
                "INSERT OR REPLACE INTO previews (path, entrypoint, content, saved_at) VALUES (?1, ?2, ?3, ?4)",
                params![path, entrypoint, content, saved_at],
            )?;
            connection.execute(
                "DELETE FROM previews WHERE rowid NOT IN (SELECT rowid FROM previews ORDER BY saved_at DESC LIMIT ?1)",
                params![MAX_PREVIEWS],
            )?;
            Ok(())
        })
    }

    pub fn move_previews(&self, from: &str, to: &str) -> Result<(), String> {
        self.with(|connection| {
            connection.execute(
                "UPDATE OR REPLACE previews
                 SET path = ?2 || substr(path, length(?1) + 1)
                 WHERE path = ?1 OR substr(path, 1, length(?1) + 1) = ?1 || '/'",
                params![from, to],
            )?;
            Ok(())
        })
    }

    pub fn forget_previews(&self, path: &str) -> Result<(), String> {
        self.with(|connection| {
            connection.execute(
                "DELETE FROM previews
                 WHERE path = ?1 OR substr(path, 1, length(?1) + 1) = ?1 || '/'",
                params![path],
            )?;
            Ok(())
        })
    }

    pub fn shortcuts(&self) -> Result<Vec<Shortcut>, String> {
        self.with(|connection| {
            let mut statement =
                connection.prepare("SELECT id, name, path FROM shortcuts ORDER BY created_at")?;
            let rows = statement.query_map([], |row| {
                Ok(Shortcut::new(row.get(0)?, row.get(1)?, row.get(2)?))
            })?;
            rows.collect()
        })
    }

    pub fn shortcut(&self, id: &str) -> Result<Option<Shortcut>, String> {
        self.with(|connection| {
            connection
                .query_row(
                    "SELECT id, name, path FROM shortcuts WHERE id = ?1",
                    params![id],
                    |row| Ok(Shortcut::new(row.get(0)?, row.get(1)?, row.get(2)?)),
                )
                .optional()
        })
    }

    pub fn add_shortcut(&self, id: &str, name: &str, path: &str) -> Result<(), String> {
        self.with(|connection| {
            connection.execute(
                "INSERT INTO shortcuts (id, name, path, created_at) VALUES (?1, ?2, ?3, ?4)",
                params![id, name, path, chrono::Utc::now().to_rfc3339()],
            )?;
            Ok(())
        })
    }

    pub fn remove_shortcut(&self, id: &str) -> Result<(), String> {
        self.with(|connection| {
            connection.execute("DELETE FROM shortcuts WHERE id = ?1", params![id])?;
            Ok(())
        })
    }

    pub fn folder_color(&self, path: &str) -> Result<Option<String>, String> {
        self.with(|connection| {
            connection
                .query_row(
                    "SELECT color FROM folder_colors WHERE path = ?1",
                    params![path],
                    |row| row.get(0),
                )
                .optional()
        })
    }

    pub fn set_folder_color(&self, path: &str, color: Option<&str>) -> Result<(), String> {
        self.with(|connection| {
            match color {
                Some(color) => connection.execute(
                    "INSERT INTO folder_colors (path, color) VALUES (?1, ?2)
                     ON CONFLICT(path) DO UPDATE SET color = excluded.color",
                    params![path, color],
                )?,
                None => connection.execute("DELETE FROM folder_colors WHERE path = ?1", params![path])?,
            };
            Ok(())
        })
    }

    pub fn move_folder_colors(&self, from: &str, to: &str) -> Result<(), String> {
        self.with(|connection| {
            connection.execute(
                "UPDATE folder_colors
                 SET path = ?2 || substr(path, length(?1) + 1)
                 WHERE path = ?1 OR substr(path, 1, length(?1) + 1) = ?1 || '/'",
                params![from, to],
            )?;
            Ok(())
        })
    }

    pub fn forget_folder_colors(&self, path: &str) -> Result<(), String> {
        self.with(|connection| {
            connection.execute(
                "DELETE FROM folder_colors
                 WHERE path = ?1 OR substr(path, 1, length(?1) + 1) = ?1 || '/'",
                params![path],
            )?;
            Ok(())
        })
    }

    pub fn cloud_cache(&self, key: &str) -> Result<Option<String>, String> {
        self.with(|connection| {
            connection
                .query_row(
                    "SELECT payload FROM cloud_cache WHERE key = ?1",
                    params![key],
                    |row| row.get(0),
                )
                .optional()
        })
    }

    pub fn save_cloud_cache(&self, key: &str, payload: &str) -> Result<(), String> {
        self.with(|connection| {
            connection.execute(
                "INSERT INTO cloud_cache (key, payload, cached_at)
                 VALUES (?1, ?2, ?3)
                 ON CONFLICT(key) DO UPDATE SET
                   payload = excluded.payload,
                   cached_at = excluded.cached_at",
                params![key, payload, chrono::Utc::now().to_rfc3339()],
            )?;
            Ok(())
        })
    }
}
