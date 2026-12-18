use rusqlite::params;

use crate::db::Store;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Folder,
    Document,
    Project,
    Drawing,
}

impl Kind {
    pub fn as_str(self) -> &'static str {
        match self {
            Kind::Folder => "folder",
            Kind::Document => "document",
            Kind::Project => "project",
            Kind::Drawing => "drawing",
        }
    }

    fn parse(value: &str) -> Option<Self> {
        match value {
            "folder" => Some(Kind::Folder),
            "document" => Some(Kind::Document),
            "project" => Some(Kind::Project),
            "drawing" => Some(Kind::Drawing),
            _ => None,
        }
    }
}

#[derive(Clone)]
pub struct Record {
    pub kind: Kind,
    pub cloud_id: String,
    pub path: String,
    pub synced_path: String,
    pub name: String,
    pub folder_id: Option<String>,
    pub cloud_updated_at: Option<String>,
    pub local_modified: Option<i64>,
}

impl Record {
    pub fn new(kind: Kind, cloud_id: &str, path: &str, name: &str, folder_id: Option<&str>) -> Self {
        Record {
            kind,
            cloud_id: cloud_id.to_string(),
            path: path.to_string(),
            synced_path: path.to_string(),
            name: name.to_string(),
            folder_id: folder_id.map(str::to_string),
            cloud_updated_at: None,
            local_modified: None,
        }
    }
}

fn account() -> String {
    crate::accounts::saved::active_key().unwrap_or_default()
}

pub fn load(store: &Store, space: &str) -> Result<Vec<Record>, String> {
    let rows: Vec<(String, String, String, String, String, Option<String>, Option<String>, Option<i64>)> = store.with(|connection| {
        let mut statement = connection.prepare(
            "SELECT kind, cloud_id, path, synced_path, name, folder_id, cloud_updated_at, local_modified
             FROM mirror_items WHERE account_key = ?1 AND space = ?2",
        )?;
        let rows = statement.query_map(params![account(), space], |row| {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?, row.get(4)?, row.get(5)?, row.get(6)?, row.get(7)?))
        })?;
        rows.collect::<rusqlite::Result<Vec<_>>>()
    })?;
    Ok(rows
        .into_iter()
        .filter_map(|(kind, cloud_id, path, synced_path, name, folder_id, cloud_updated_at, local_modified)| {
            Some(Record { kind: Kind::parse(&kind)?, cloud_id, path, synced_path, name, folder_id, cloud_updated_at, local_modified })
        })
        .collect())
}

pub fn save(store: &Store, space: &str, record: &Record) -> Result<(), String> {
    store.with(|connection| {
        connection.execute(
            "INSERT INTO mirror_items (account_key, space, kind, cloud_id, path, synced_path, name, folder_id, cloud_updated_at, local_modified)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)
             ON CONFLICT(account_key, space, kind, cloud_id) DO UPDATE SET
               path = excluded.path,
               synced_path = excluded.synced_path,
               name = excluded.name,
               folder_id = excluded.folder_id,
               cloud_updated_at = excluded.cloud_updated_at,
               local_modified = excluded.local_modified",
            params![
                account(),
                space,
                record.kind.as_str(),
                record.cloud_id,
                record.path,
                record.synced_path,
                record.name,
                record.folder_id,
                record.cloud_updated_at,
                record.local_modified
            ],
        )?;
        Ok(())
    })
}

pub fn forget(store: &Store, space: &str, record: &Record) -> Result<(), String> {
    store.with(|connection| {
        connection.execute(
            "DELETE FROM mirror_items WHERE account_key = ?1 AND space = ?2 AND kind = ?3 AND cloud_id = ?4",
            params![account(), space, record.kind.as_str(), record.cloud_id],
        )?;
        Ok(())
    })
}

pub fn forget_all(store: &Store) -> Result<(), String> {
    store.with(|connection| {
        connection.execute("DELETE FROM mirror_items WHERE account_key = ?1", params![account()])?;
        Ok(())
    })
}

pub fn shift_synced_paths(store: &Store, from: &str, to: &str) -> Result<(), String> {
    store.with(|connection| {
        connection.execute(
            "UPDATE mirror_items SET synced_path = ?2 || substr(synced_path, length(?1) + 1)
             WHERE synced_path = ?1 OR substr(synced_path, 1, length(?1) + 1) = ?1 || '/'",
            params![from, to],
        )?;
        Ok(())
    })
}
