use serde::Serialize;

use super::cloud::{Connection, Snapshot};
use super::layout::Layout;
use super::records::{self, Record};

#[derive(Serialize, Default, Clone)]
pub struct MirrorReport {
    pub downloaded: usize,
    pub uploaded: usize,
    pub renamed: usize,
    pub trashed_here: usize,
    pub trashed_in_cloud: usize,
    pub folders_created: usize,
    pub problems: Vec<String>,
}

impl MirrorReport {
    pub fn add(&mut self, other: MirrorReport) {
        self.downloaded += other.downloaded;
        self.uploaded += other.uploaded;
        self.renamed += other.renamed;
        self.trashed_here += other.trashed_here;
        self.trashed_in_cloud += other.trashed_in_cloud;
        self.folders_created += other.folders_created;
        self.problems.extend(other.problems);
    }
}

#[derive(Clone, Copy)]
pub struct Features {
    pub renames: bool,
    pub drawings: bool,
}

pub struct SpaceSync<'a> {
    pub layout: Layout<'a>,
    pub cloud: &'a Connection<'a>,
    pub key: String,
    pub root: String,
    pub writable: bool,
    pub shared: bool,
    pub features: Features,
    pub snapshot: Snapshot,
    pub records: Vec<Record>,
    pub report: MirrorReport,
}

impl SpaceSync<'_> {
    pub fn problem(&mut self, context: &str, error: String) {
        self.report.problems.push(format!("{context}: {error}"));
    }

    pub fn remember(&mut self, record: Record) {
        if let Err(error) = records::save(self.layout.store, &self.key, &record) {
            self.problem(&record.path, error);
        }
        self.records.retain(|existing| !(existing.kind == record.kind && existing.cloud_id == record.cloud_id));
        self.records.push(record);
    }

    pub fn forget(&mut self, record: &Record) {
        if let Err(error) = records::forget(self.layout.store, &self.key, record) {
            self.problem(&record.path, error);
        }
        self.records.retain(|existing| !(existing.kind == record.kind && existing.cloud_id == record.cloud_id));
    }

    pub fn reload_records(&mut self) {
        match records::load(self.layout.store, &self.key) {
            Ok(loaded) => self.records = loaded,
            Err(error) => self.problem("mirror records", error),
        }
    }

    pub fn is_recorded(&self, path: &str) -> bool {
        self.records.iter().any(|record| record.path == path)
    }

    pub fn run(mut self) -> MirrorReport {
        self.reload_records();
        self.reconcile();
        self.discover();
        self.report
    }
}
