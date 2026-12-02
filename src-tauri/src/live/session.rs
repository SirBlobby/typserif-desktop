use std::collections::{HashMap, HashSet};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};

use tauri::ipc::Channel;
use tauri::{AppHandle, Manager};
use typst::diag::Warned;
use typst::format::Complete;
use typst_layout::PagedDocument;
use typst_svg::SvgOptions;

use super::drawing;
use super::files::ReusedFiles;
use super::messages::{LiveMessage, LiveRequest};
use crate::compiler::{extract_stats, svg_options};
use crate::db::Store;
use crate::diagnostics::{self, Diagnostic};
use crate::world::{ProjectWorld, SourceCache};
use crate::{latex, speaker_notes, workspace};

const STACK_BYTES: usize = 64 * 1024 * 1024;

pub struct Compiled {
    pub seq: u64,
    pub world: ProjectWorld,
    pub document: PagedDocument,
}

type LatestCompiled = Arc<Mutex<Option<Arc<Compiled>>>>;

pub struct Session {
    requests: Sender<LiveRequest>,
    latest: LatestCompiled,
}

impl Session {
    pub fn start(app: AppHandle, path: String, channel: Channel<LiveMessage>) -> std::io::Result<Self> {
        let (requests, receiver) = mpsc::channel();
        let latest = LatestCompiled::default();
        let worker = Worker {
            app,
            path,
            channel,
            requests: receiver,
            next_request: None,
            latest: latest.clone(),
            files: ReusedFiles::default(),
            sources: SourceCache::default(),
            held: HashSet::new(),
        };
        std::thread::Builder::new()
            .name("live-preview".to_string())
            .stack_size(STACK_BYTES)
            .spawn(move || worker.run())?;
        Ok(Self { requests, latest })
    }

    pub fn request(&self, request: LiveRequest) -> Result<(), String> {
        self.requests.send(request).map_err(|_| "The preview has stopped".to_string())
    }

    pub fn compiled(&self, seq: u64) -> Option<Arc<Compiled>> {
        let latest = self.latest.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        latest.clone().filter(|compiled| compiled.seq == seq)
    }
}

struct Worker {
    app: AppHandle,
    path: String,
    channel: Channel<LiveMessage>,
    requests: Receiver<LiveRequest>,
    next_request: Option<LiveRequest>,
    latest: LatestCompiled,
    files: ReusedFiles,
    sources: SourceCache,
    held: HashSet<String>,
}

impl Worker {
    fn run(mut self) {
        while let Some(request) = self.newest_request() {
            let seq = request.seq;
            if catch_unwind(AssertUnwindSafe(|| self.compile(request))).is_err() {
                self.sources = SourceCache::default();
                self.held.clear();
                self.fail(seq, vec![Diagnostic::error("The compiler stopped unexpectedly".to_string())]);
            }
        }
    }

    fn newest_request(&mut self) -> Option<LiveRequest> {
        let mut request = match self.next_request.take() {
            Some(request) => request,
            None => self.requests.recv().ok()?,
        };
        while let Ok(newer) = self.requests.try_recv() {
            request = newer;
        }
        Some(request)
    }

    fn superseded(&mut self) -> bool {
        if self.next_request.is_none() {
            self.next_request = self.requests.try_recv().ok();
        }
        self.next_request.is_some()
    }

    fn fail(&self, seq: u64, diagnostics: Vec<Diagnostic>) {
        let _ = self.channel.send(LiveMessage::Failed { seq, diagnostics });
    }

    fn compile(&mut self, request: LiveRequest) {
        let seq = request.seq;
        let store = self.app.state::<Store>();
        let input = workspace::target_compile_input(&self.app, &store, &self.path, request.entrypoint, request.overrides);
        let (entrypoint, files) = match input {
            Ok(input) => input,
            Err(message) => return self.fail(seq, vec![Diagnostic::error(message)]),
        };

        let locatable = !latex::is_latex_file(&entrypoint);
        let (entrypoint, files) = latex::with_generated_entrypoint(entrypoint, files);
        let world = ProjectWorld::with_sources(entrypoint, self.files.refresh(files), false, self.sources.clone());
        let Warned { output, warnings } = typst::compile::<PagedDocument>(&world);
        let document = match output {
            Ok(document) => document,
            Err(errors) => return self.fail(seq, diagnostics::collect(&world, locatable, errors)),
        };
        let warnings = diagnostics::collect(&world, locatable, warnings);
        self.deliver(request.visible, locatable, warnings, Arc::new(Compiled { seq, world, document }));
    }

    fn deliver(&mut self, visible_pages: Vec<usize>, locatable: bool, diagnostics: Vec<Diagnostic>, compiled: Arc<Compiled>) {
        let Compiled { seq, world, document } = &*compiled;
        let options = svg_options(document);
        let hashes = drawing::page_hashes(document, &options);
        let current: HashSet<&String> = hashes.iter().collect();
        self.held.retain(|hash| current.contains(hash));
        let order = drawing::drawing_order(&hashes, &self.held, &visible_pages);

        let pages = self.draw(document, &options, &hashes, &order.visible);
        let latest = locatable.then(|| compiled.clone());
        *self.latest.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) = latest;
        let stats = extract_stats(document);
        let _ = self.channel.send(LiveMessage::Update { seq: *seq, hashes: hashes.clone(), pages, stats, diagnostics });

        if self.superseded() {
            return;
        }
        let pages = self.draw(document, &options, &hashes, &order.remaining);
        let notes = speaker_notes::page_notes(world, document);
        let _ = self.channel.send(LiveMessage::Rest { seq: *seq, pages, notes });
    }

    fn draw(&mut self, document: &PagedDocument, options: &SvgOptions<Complete>, hashes: &[String], indices: &[usize]) -> HashMap<String, String> {
        let pages: HashMap<String, String> = drawing::draw(document, options, indices)
            .into_iter()
            .map(|(index, svg)| (hashes[index].clone(), svg))
            .collect();
        self.held.extend(pages.keys().cloned());
        pages
    }
}
