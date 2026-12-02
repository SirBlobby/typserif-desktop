use std::collections::HashMap;
use std::path::PathBuf;

use notify::{Event, RecommendedWatcher, RecursiveMode, Watcher};

use super::linked_items::LinkedItem;

pub struct FolderWatcher {
    watcher: RecommendedWatcher,
    watched: HashMap<PathBuf, RecursiveMode>,
}

impl FolderWatcher {
    pub fn new(on_change: impl Fn(PathBuf) + Send + 'static) -> Result<Self, String> {
        let watcher = notify::recommended_watcher(move |result: notify::Result<Event>| {
            let Ok(event) = result else {
                return;
            };
            if event.kind.is_access() {
                return;
            }
            for path in event.paths {
                on_change(path);
            }
        })
        .map_err(|e| e.to_string())?;
        Ok(Self { watcher, watched: HashMap::new() })
    }

    pub fn watch_items(&mut self, items: &[LinkedItem]) {
        let mut wanted: HashMap<PathBuf, RecursiveMode> = HashMap::new();
        for (folder, mode) in items.iter().filter_map(LinkedItem::watched_folder) {
            let current = wanted.entry(folder).or_insert(mode);
            if mode == RecursiveMode::Recursive {
                *current = mode;
            }
        }

        let outdated: Vec<PathBuf> = self
            .watched
            .iter()
            .filter(|(folder, mode)| wanted.get(*folder) != Some(*mode))
            .map(|(folder, _)| folder.clone())
            .collect();
        for folder in outdated {
            let _ = self.watcher.unwatch(&folder);
            self.watched.remove(&folder);
        }

        for (folder, mode) in wanted {
            if !self.watched.contains_key(&folder) && self.watcher.watch(&folder, mode).is_ok() {
                self.watched.insert(folder, mode);
            }
        }
    }
}
