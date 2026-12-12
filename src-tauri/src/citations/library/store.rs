use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicU64, Ordering};

use rusqlite::params;
use serde::Serialize;
use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::citations::csl::{base_key, is_valid_key, unique_key, CslItem};
use crate::db::Store;

static ID_COUNTER: AtomicU64 = AtomicU64::new(0);

#[derive(Serialize, Clone)]
pub struct ReferenceItem {
    pub id: String,
    pub citation_key: String,
    pub csl: Value,
    pub source: String,
    pub zotero_library: Option<String>,
    pub zotero_key: Option<String>,
    pub zotero_version: Option<i64>,
    pub collections: Vec<String>,
    pub updated_at: Option<String>,
}

#[derive(Serialize, Clone)]
pub struct Collection {
    pub id: String,
    pub name: String,
}

pub fn new_id() -> String {
    let mut hasher = Sha256::new();
    hasher.update(chrono::Utc::now().timestamp_nanos_opt().unwrap_or_default().to_le_bytes());
    hasher.update(ID_COUNTER.fetch_add(1, Ordering::SeqCst).to_le_bytes());
    hasher.finalize().iter().take(12).map(|byte| format!("{byte:02x}")).collect()
}

fn now() -> String {
    chrono::Utc::now().to_rfc3339()
}

fn memberships(store: &Store) -> Result<HashMap<String, Vec<String>>, String> {
    store.with(|connection| {
        let mut statement = connection.prepare("SELECT item_id, collection_id FROM reference_memberships")?;
        let rows = statement.query_map([], |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?)))?;
        let mut map: HashMap<String, Vec<String>> = HashMap::new();
        for row in rows {
            let (item, collection) = row?;
            map.entry(item).or_default().push(collection);
        }
        Ok(map)
    })
}

pub fn list(store: &Store) -> Result<Vec<ReferenceItem>, String> {
    let mut members = memberships(store)?;
    let rows: Vec<(String, String, String, String, Option<String>)> = store.with(|connection| {
        let mut statement = connection.prepare("SELECT id, citation_key, csl, source, updated_at FROM reference_items ORDER BY LOWER(citation_key)")?;
        let rows = statement.query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?, row.get(4)?)))?;
        rows.collect::<rusqlite::Result<Vec<_>>>()
    })?;
    Ok(rows
        .into_iter()
        .map(|(id, citation_key, csl, source, updated_at)| ReferenceItem {
            collections: members.remove(&id).unwrap_or_default(),
            id,
            citation_key,
            csl: serde_json::from_str(&csl).unwrap_or(Value::Null),
            source,
            zotero_library: None,
            zotero_key: None,
            zotero_version: None,
            updated_at,
        })
        .collect())
}

fn taken_keys(store: &Store, except: Option<&str>) -> Result<HashSet<String>, String> {
    Ok(list(store)?.into_iter().filter(|item| Some(item.id.as_str()) != except).map(|item| item.citation_key).collect())
}

fn choose_key(csl: &Value, taken: &mut HashSet<String>) -> String {
    let item = CslItem::new(csl);
    match item.citation_key().filter(|key| is_valid_key(key) && !taken.contains(key)) {
        Some(key) => {
            taken.insert(key.clone());
            key
        }
        None => unique_key(&base_key(&item), taken),
    }
}

pub fn insert_many(store: &Store, items: Vec<(Value, &str)>) -> Result<Vec<String>, String> {
    let mut taken = taken_keys(store, None)?;
    let mut ids = Vec::with_capacity(items.len());
    for (csl, source) in items {
        let id = new_id();
        let key = choose_key(&csl, &mut taken);
        let text = serde_json::to_string(&csl).map_err(|e| e.to_string())?;
        store.with(|connection| {
            connection.execute(
                "INSERT INTO reference_items (id, citation_key, csl, source, updated_at) VALUES (?1, ?2, ?3, ?4, ?5)",
                params![id, key, text, source, now()],
            )
        })?;
        ids.push(id);
    }
    Ok(ids)
}

pub fn update(store: &Store, item_id: &str, csl: Value) -> Result<(), String> {
    let mut taken = taken_keys(store, Some(item_id))?;
    let key = choose_key(&csl, &mut taken);
    let text = serde_json::to_string(&csl).map_err(|e| e.to_string())?;
    let changed = store.with(|connection| {
        connection.execute(
            "UPDATE reference_items SET citation_key = ?2, csl = ?3, updated_at = ?4 WHERE id = ?1",
            params![item_id, key, text, now()],
        )
    })?;
    if changed == 0 {
        return Err("This reference is no longer in the library".to_string());
    }
    Ok(())
}

pub fn remove(store: &Store, ids: &[String]) -> Result<(), String> {
    store.with(|connection| {
        for id in ids {
            connection.execute("DELETE FROM reference_memberships WHERE item_id = ?1", params![id])?;
            connection.execute("DELETE FROM reference_items WHERE id = ?1", params![id])?;
        }
        Ok(())
    })
}

pub fn collections(store: &Store) -> Result<Vec<Collection>, String> {
    store.with(|connection| {
        let mut statement = connection.prepare("SELECT id, name FROM reference_collections ORDER BY LOWER(name)")?;
        let rows = statement.query_map([], |row| Ok(Collection { id: row.get(0)?, name: row.get(1)? }))?;
        rows.collect::<rusqlite::Result<Vec<_>>>()
    })
}

fn checked_name(name: &str) -> Result<String, String> {
    let name = name.trim();
    if name.is_empty() {
        return Err("A collection needs a name".to_string());
    }
    Ok(name.chars().take(200).collect())
}

pub fn create_collection(store: &Store, name: &str) -> Result<Collection, String> {
    let collection = Collection { id: new_id(), name: checked_name(name)? };
    store.with(|connection| connection.execute("INSERT INTO reference_collections (id, name) VALUES (?1, ?2)", params![collection.id, collection.name]))?;
    Ok(collection)
}

pub fn rename_collection(store: &Store, collection_id: &str, name: &str) -> Result<(), String> {
    let name = checked_name(name)?;
    store.with(|connection| connection.execute("UPDATE reference_collections SET name = ?2 WHERE id = ?1", params![collection_id, name]))?;
    Ok(())
}

pub fn delete_collection(store: &Store, collection_id: &str) -> Result<(), String> {
    store.with(|connection| {
        connection.execute("DELETE FROM reference_memberships WHERE collection_id = ?1", params![collection_id])?;
        connection.execute("DELETE FROM reference_collections WHERE id = ?1", params![collection_id])?;
        Ok(())
    })
}

pub fn set_membership(store: &Store, collection_id: &str, ids: &[String], add: bool) -> Result<(), String> {
    if !collections(store)?.iter().any(|collection| collection.id == collection_id) {
        return Err("This collection no longer exists".to_string());
    }
    store.with(|connection| {
        for id in ids {
            if add {
                connection.execute(
                    "INSERT OR IGNORE INTO reference_memberships (item_id, collection_id) VALUES (?1, ?2)",
                    params![id, collection_id],
                )?;
            } else {
                connection.execute(
                    "DELETE FROM reference_memberships WHERE item_id = ?1 AND collection_id = ?2",
                    params![id, collection_id],
                )?;
            }
        }
        Ok(())
    })
}
