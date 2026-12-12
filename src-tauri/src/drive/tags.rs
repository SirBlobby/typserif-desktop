use rusqlite::params;
use serde::Serialize;
use tauri::State;

use crate::citations::library::store::new_id;
use crate::db::Store;

const MAX_NAME_LENGTH: usize = 40;

#[derive(Serialize)]
pub struct DeviceTag {
    id: String,
    name: String,
    color: String,
}

#[derive(Serialize)]
pub struct TaggedPath {
    tag_id: String,
    path: String,
}

#[derive(Serialize)]
pub struct DeviceTags {
    tags: Vec<DeviceTag>,
    items: Vec<TaggedPath>,
}

fn checked_name(name: &str) -> Result<String, String> {
    let name: String = name.trim().chars().take(MAX_NAME_LENGTH).collect();
    if name.is_empty() {
        return Err("A tag needs a name".to_string());
    }
    Ok(name)
}

fn checked_color(color: &str) -> Result<String, String> {
    let valid = color.len() == 7 && color.starts_with('#') && color[1..].chars().all(|character| character.is_ascii_hexdigit());
    if valid { Ok(color.to_string()) } else { Err("Tag colors are written like #3b82f6".to_string()) }
}

fn tag(store: &Store, id: &str) -> Result<DeviceTag, String> {
    store.with(|connection| {
        connection.query_row("SELECT id, name, color FROM device_tags WHERE id = ?1", params![id], |row| {
            Ok(DeviceTag { id: row.get(0)?, name: row.get(1)?, color: row.get(2)? })
        })
    })
}

pub fn forget_paths(store: &Store, path: &str) -> Result<(), String> {
    store.with(|connection| {
        connection.execute(
            "DELETE FROM device_tag_items WHERE path = ?1 OR substr(path, 1, length(?1) + 1) = ?1 || '/'",
            params![path],
        )?;
        Ok(())
    })
}

#[tauri::command]
pub fn device_tags(store: State<'_, Store>) -> Result<DeviceTags, String> {
    store.with(|connection| {
        let mut statement = connection.prepare("SELECT id, name, color FROM device_tags ORDER BY LOWER(name)")?;
        let tags = statement
            .query_map([], |row| Ok(DeviceTag { id: row.get(0)?, name: row.get(1)?, color: row.get(2)? }))?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        let mut statement = connection.prepare("SELECT tag_id, path FROM device_tag_items")?;
        let items = statement
            .query_map([], |row| Ok(TaggedPath { tag_id: row.get(0)?, path: row.get(1)? }))?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(DeviceTags { tags, items })
    })
}

#[tauri::command]
pub fn device_tag_create(store: State<'_, Store>, name: String, color: String) -> Result<DeviceTag, String> {
    let created = DeviceTag { id: new_id(), name: checked_name(&name)?, color: checked_color(&color)? };
    store.with(|connection| {
        connection.execute("INSERT INTO device_tags (id, name, color) VALUES (?1, ?2, ?3)", params![created.id, created.name, created.color])
    })?;
    Ok(created)
}

#[tauri::command]
pub fn device_tag_update(store: State<'_, Store>, id: String, name: Option<String>, color: Option<String>) -> Result<DeviceTag, String> {
    if let Some(name) = name {
        let name = checked_name(&name)?;
        store.with(|connection| connection.execute("UPDATE device_tags SET name = ?2 WHERE id = ?1", params![id, name]))?;
    }
    if let Some(color) = color {
        let color = checked_color(&color)?;
        store.with(|connection| connection.execute("UPDATE device_tags SET color = ?2 WHERE id = ?1", params![id, color]))?;
    }
    tag(&store, &id)
}

#[tauri::command]
pub fn device_tag_delete(store: State<'_, Store>, id: String) -> Result<(), String> {
    store.with(|connection| {
        connection.execute("DELETE FROM device_tag_items WHERE tag_id = ?1", params![id])?;
        connection.execute("DELETE FROM device_tags WHERE id = ?1", params![id])?;
        Ok(())
    })
}

#[tauri::command]
pub fn device_tag_set(store: State<'_, Store>, tag_id: String, path: String, tagged: bool) -> Result<(), String> {
    tag(&store, &tag_id)?;
    store.with(|connection| {
        if tagged {
            connection.execute("INSERT OR IGNORE INTO device_tag_items (tag_id, path) VALUES (?1, ?2)", params![tag_id, path])?;
        } else {
            connection.execute("DELETE FROM device_tag_items WHERE tag_id = ?1 AND path = ?2", params![tag_id, path])?;
        }
        Ok(())
    })
}
