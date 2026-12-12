pub mod diff;
mod parse;
pub mod store;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use tauri::State;

use crate::citations::format::{render_library, BibliographyFormat};
use crate::citations::identifiers::parse_identifier;
use crate::citations::sources::fetch_csl;
use crate::db::Store;
use diff::{diff, merged, Diff, Incoming};
use store::{Collection, ReferenceItem};

const DEVICE_LIBRARY: &str = "device";

#[derive(Serialize)]
pub struct LibraryView {
    account_id: String,
    can_edit: bool,
    items: Vec<ReferenceItem>,
    collections: Vec<Collection>,
}

#[derive(Serialize)]
pub struct AddedItem {
    id: String,
}

#[derive(Deserialize)]
pub struct UpdateRequest {
    item_id: String,
    incoming: Incoming,
}

#[derive(Deserialize)]
pub struct ApplyRequest {
    add: Vec<Incoming>,
    update: Vec<UpdateRequest>,
    remove: Vec<String>,
    collection_id: Option<String>,
}

#[derive(Serialize)]
pub struct ApplySummary {
    added: usize,
    updated: usize,
    removed: usize,
}

fn add_to_collection(store: &Store, collection_id: Option<String>, ids: &[String]) -> Result<(), String> {
    match collection_id.filter(|id| !id.is_empty()) {
        Some(collection_id) => store::set_membership(store, &collection_id, ids, true),
        None => Ok(()),
    }
}

fn first(ids: Vec<String>) -> AddedItem {
    AddedItem { id: ids.into_iter().next().unwrap_or_default() }
}

#[tauri::command]
pub fn device_references(store: State<'_, Store>) -> Result<LibraryView, String> {
    Ok(LibraryView {
        account_id: DEVICE_LIBRARY.to_string(),
        can_edit: true,
        items: store::list(&store)?,
        collections: store::collections(&store)?,
    })
}

#[tauri::command]
pub fn device_reference_add(store: State<'_, Store>, csl: Value, collection_id: Option<String>) -> Result<AddedItem, String> {
    let ids = store::insert_many(&store, vec![(csl, "manual")])?;
    add_to_collection(&store, collection_id, &ids)?;
    Ok(first(ids))
}

#[tauri::command(async)]
pub fn device_reference_lookup(store: State<'_, Store>, identifier: String, collection_id: Option<String>) -> Result<AddedItem, String> {
    let csl = fetch_csl(&parse_identifier(&identifier)?)?;
    let ids = store::insert_many(&store, vec![(csl, "lookup")])?;
    add_to_collection(&store, collection_id, &ids)?;
    Ok(first(ids))
}

#[tauri::command]
pub fn device_reference_update(store: State<'_, Store>, item_id: String, csl: Value) -> Result<(), String> {
    store::update(&store, &item_id, csl)
}

#[tauri::command]
pub fn device_references_remove(store: State<'_, Store>, ids: Vec<String>) -> Result<(), String> {
    store::remove(&store, &ids)
}

#[tauri::command]
pub fn device_collection_create(store: State<'_, Store>, name: String) -> Result<Collection, String> {
    store::create_collection(&store, &name)
}

#[tauri::command]
pub fn device_collection_rename(store: State<'_, Store>, collection_id: String, name: String) -> Result<(), String> {
    store::rename_collection(&store, &collection_id, &name)
}

#[tauri::command]
pub fn device_collection_delete(store: State<'_, Store>, collection_id: String) -> Result<(), String> {
    store::delete_collection(&store, &collection_id)
}

#[tauri::command]
pub fn device_collection_membership(store: State<'_, Store>, collection_id: String, ids: Vec<String>, add: bool) -> Result<(), String> {
    store::set_membership(&store, &collection_id, &ids, add)
}

#[tauri::command]
pub fn device_references_preview_import(store: State<'_, Store>, file_name: String, text: String) -> Result<Diff, String> {
    let incoming = parse::parse_file(&file_name, &text)?.into_iter().map(|csl| Incoming { csl, zotero: None }).collect();
    Ok(diff(&store::list(&store)?, incoming, None))
}

#[tauri::command]
pub fn device_references_apply_import(store: State<'_, Store>, request: ApplyRequest) -> Result<ApplySummary, String> {
    let current = store::list(&store)?;
    let added = store::insert_many(&store, request.add.into_iter().map(|incoming| (incoming.csl, "file")).collect())?;
    add_to_collection(&store, request.collection_id.clone(), &added)?;
    let mut updated = 0;
    for change in &request.update {
        let Some(existing) = current.iter().find(|item| item.id == change.item_id) else { continue };
        store::update(&store, &existing.id, merged(&existing.csl, &change.incoming.csl))?;
        updated += 1;
    }
    let updated_ids: Vec<String> = request.update.iter().map(|change| change.item_id.clone()).collect();
    add_to_collection(&store, request.collection_id, &updated_ids)?;
    store::remove(&store, &request.remove)?;
    Ok(ApplySummary { added: added.len(), updated, removed: request.remove.len() })
}

pub fn export_bibtex(store: &Store, collection_id: Option<&str>) -> Result<String, String> {
    let items: Vec<Value> = store::list(store)?
        .into_iter()
        .filter(|item| collection_id.map_or(true, |collection| item.collections.iter().any(|id| id == collection)))
        .map(|item| {
            let mut csl = item.csl;
            if let Some(object) = csl.as_object_mut() {
                object.insert("citation-key".to_string(), Value::String(item.citation_key));
            }
            csl
        })
        .collect();
    Ok(render_library(BibliographyFormat::Bibtex, &items).0)
}

#[tauri::command]
pub fn device_references_export(store: State<'_, Store>, collection_id: Option<String>) -> Result<String, String> {
    export_bibtex(&store, collection_id.as_deref())
}
