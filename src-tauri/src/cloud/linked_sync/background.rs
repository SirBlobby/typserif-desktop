use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};

use super::folder_watcher::FolderWatcher;
use super::linked_items::{linked_items, ItemKind, LinkedItem};
use crate::db::Store;
use crate::cloud::sync::{LocalDeletions, SyncReport};
use crate::cloud::socket::DeviceEvent;

const OPEN_ITEM_CHANGED_EVENT: &str = "cloud://open-item-changed";
const BACKGROUND_SYNC_EVENT: &str = "cloud://background-sync";

const TICK: Duration = Duration::from_secs(1);
const REFRESH_INTERVAL: Duration = Duration::from_secs(10);
const CHANGE_DELAY: Duration = Duration::from_secs(3);
const FIRST_RETRY_SECS: u64 = 60;
const MAX_RETRY_SECS: u64 = 900;

enum Message {
    FileChanged(PathBuf),
    CloudChanged(DeviceEvent),
    CheckEverything,
    Stop,
}

#[derive(Default)]
pub struct BackgroundSync {
    sender: Mutex<Option<Sender<Message>>>,
    open_item: Mutex<Option<String>>,
}

impl BackgroundSync {
    pub fn set_enabled(&self, app: &AppHandle, enabled: bool) {
        let mut sender = self.sender.lock().unwrap_or_else(PoisonError::into_inner);
        if enabled == sender.is_some() {
            return;
        }
        if let Some(running) = sender.take() {
            let _ = running.send(Message::Stop);
            return;
        }

        let (message_sender, receiver) = channel();
        let watcher_sender = message_sender.clone();
        let app = app.clone();
        std::thread::spawn(move || {
            let on_change = move |path| {
                let _ = watcher_sender.send(Message::FileChanged(path));
            };
            match FolderWatcher::new(on_change) {
                Ok(watcher) => Worker::new(app, receiver, watcher).run(),
                Err(error) => eprintln!("Background sync could not start: {error}"),
            }
        });
        *sender = Some(message_sender);
    }

    pub fn cloud_changed(&self, event: DeviceEvent) {
        self.send(Message::CloudChanged(event));
    }

    pub fn check_everything(&self) {
        self.send(Message::CheckEverything);
    }

    pub fn set_open_item(&self, path: Option<String>) {
        *self.open_item.lock().unwrap_or_else(PoisonError::into_inner) = path;
    }

    fn is_open(&self, path: &str) -> bool {
        self.open_item.lock().unwrap_or_else(PoisonError::into_inner).as_deref() == Some(path)
    }

    fn send(&self, message: Message) {
        if let Some(sender) = self.sender.lock().unwrap_or_else(PoisonError::into_inner).as_ref() {
            let _ = sender.send(message);
        }
    }
}

#[derive(Serialize, Clone)]
struct BackgroundResult {
    path: String,
    conflicts: usize,
}

struct Job {
    due: Instant,
    check_cloud: bool,
    failures: u32,
}

struct Worker {
    app: AppHandle,
    receiver: Receiver<Message>,
    watcher: FolderWatcher,
    items: Vec<LinkedItem>,
    jobs: HashMap<String, Job>,
    next_refresh: Instant,
}

impl Worker {
    fn new(app: AppHandle, receiver: Receiver<Message>, watcher: FolderWatcher) -> Self {
        Self { app, receiver, watcher, items: Vec::new(), jobs: HashMap::new(), next_refresh: Instant::now() }
    }

    fn run(mut self) {
        loop {
            if Instant::now() >= self.next_refresh {
                self.refresh_items();
            }
            match self.receiver.recv_timeout(TICK) {
                Ok(Message::Stop) | Err(RecvTimeoutError::Disconnected) => return,
                Ok(message) => self.receive(message),
                Err(RecvTimeoutError::Timeout) => {}
            }
            self.run_next_due_job();
        }
    }

    fn refresh_items(&mut self) {
        self.next_refresh = Instant::now() + REFRESH_INTERVAL;
        let Ok(items) = linked_items(&self.app, &self.app.state::<Store>()) else {
            return;
        };
        self.watcher.watch_items(&items);

        let added: Vec<String> = items
            .iter()
            .filter(|item| !self.items.iter().any(|known| known.path == item.path && known.cloud_id == item.cloud_id))
            .map(|item| item.path.clone())
            .collect();
        self.items = items;
        for path in added {
            self.schedule(path, true);
        }
    }

    fn receive(&mut self, message: Message) {
        let (affected, check_cloud): (Vec<String>, bool) = match message {
            Message::FileChanged(changed) => (self.paths_where(|item| item.contains(&changed)), false),
            Message::CloudChanged(event) => (self.paths_where(|item| item.matches(&event)), true),
            Message::CheckEverything => (self.paths_where(|_| true), true),
            Message::Stop => return,
        };
        for path in affected {
            self.schedule(path, check_cloud);
        }
    }

    fn paths_where(&self, is_affected: impl Fn(&LinkedItem) -> bool) -> Vec<String> {
        self.items.iter().filter(|item| is_affected(item)).map(|item| item.path.clone()).collect()
    }

    fn schedule(&mut self, path: String, check_cloud: bool) {
        let due = Instant::now() + CHANGE_DELAY;
        let job = self.jobs.entry(path).or_insert(Job { due, check_cloud, failures: 0 });
        job.due = due;
        job.check_cloud |= check_cloud;
    }

    fn run_next_due_job(&mut self) {
        let now = Instant::now();
        let Some(path) = self.jobs.iter().find(|(_, job)| job.due <= now).map(|(path, _)| path.clone()) else {
            return;
        };
        let Some(job) = self.jobs.remove(&path) else {
            return;
        };
        let Some(item) = self.items.iter().find(|item| item.path == path).cloned() else {
            return;
        };

        if self.run_job(&item, job.check_cloud).is_err() {
            let delay = (FIRST_RETRY_SECS << job.failures.min(4)).min(MAX_RETRY_SECS);
            let retry = Job {
                due: Instant::now() + Duration::from_secs(delay),
                check_cloud: job.check_cloud,
                failures: job.failures + 1,
            };
            self.jobs.insert(path, retry);
        }
    }

    fn run_job(&self, item: &LinkedItem, check_cloud: bool) -> Result<(), String> {
        let store = self.app.state::<Store>();
        if crate::cloud::credentials(&self.app, &store).is_err() {
            return Ok(());
        }

        let is_open = self.app.state::<BackgroundSync>().is_open(&item.path);
        if (is_open || !check_cloud) && !item.has_local_changes(&store)? {
            return Ok(());
        }
        if is_open {
            let _ = self.app.emit(OPEN_ITEM_CHANGED_EVENT, &item.path);
            return Ok(());
        }

        let report = match item.kind {
            ItemKind::Project => super::sync_project(&self.app, &item.path, LocalDeletions::Keep)?,
            ItemKind::Document => super::sync_document(&self.app, &item.path)?,
        };
        if changed_anything(&report) {
            let result = BackgroundResult { path: item.path.clone(), conflicts: report.conflicts.len() };
            let _ = self.app.emit(BACKGROUND_SYNC_EVENT, result);
        }
        Ok(())
    }
}

fn changed_anything(report: &SyncReport) -> bool {
    [&report.pushed, &report.pulled, &report.deleted_local, &report.merged]
        .iter()
        .any(|paths| !paths.is_empty())
        || !report.conflicts.is_empty()
}
