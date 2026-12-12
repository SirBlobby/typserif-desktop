use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};

#[derive(Default)]
pub struct SyncLocks {
    items: Mutex<HashMap<String, Arc<Mutex<()>>>>,
}

impl SyncLocks {
    pub fn run<T>(&self, path: &str, action: impl FnOnce() -> Result<T, String>) -> Result<T, String> {
        let item_lock = {
            let mut items = self.items.lock().unwrap_or_else(PoisonError::into_inner);
            items.entry(path.to_string()).or_default().clone()
        };
        let _guard = item_lock.lock().unwrap_or_else(PoisonError::into_inner);
        action()
    }
}
