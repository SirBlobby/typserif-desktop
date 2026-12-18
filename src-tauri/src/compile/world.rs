use chrono::Datelike;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

use typst::diag::{FileError, FileResult};
use typst::format::Format;
use typst::foundations::{Bytes, Datetime, Duration};
use typst::syntax::{FileId, RootedPath, Source, VirtualPath, VirtualRoot};
use typst::text::{Font, FontBook};
use typst::World;
use typst::{Library, LibraryExt};
use typst_kit::downloader::SystemDownloader;
use typst_kit::packages::SystemPackages;

use crate::fonts::shared::shared_fonts;
use crate::packages::builtin;
use crate::packages::server as server_packages;

pub type SourceCache = Arc<Mutex<HashMap<FileId, Source>>>;

pub struct ProjectWorld {
    library: typst::utils::LazyHash<Library>,
    main: FileId,
    files: HashMap<String, Bytes>,
    sources: SourceCache,
    book: typst::utils::LazyHash<FontBook>,
    fonts: Vec<Font>,
    packages: SystemPackages,
}

fn normalize_path(path: &str) -> String {
    path.trim_start_matches('/').replace('\\', "/")
}

pub fn project_file_id(path: &str) -> Option<FileId> {
    VirtualPath::new(path)
        .ok()
        .map(|vpath| FileId::new(RootedPath::new(VirtualRoot::Project, vpath)))
}

pub fn project_path(id: FileId) -> Option<String> {
    matches!(id.root(), VirtualRoot::Project).then(|| normalize_path(id.vpath().get_without_slash()))
}

fn export_formats() -> [Format; 4] {
    [
        typst_html::FORMAT,
        typst_pdf::FORMAT,
        typst_svg::FORMAT,
        typst_render::FORMAT,
    ]
}

fn custom_fonts(name: &str, data: &[u8]) -> Vec<Font> {
    type FontCache = Mutex<HashMap<(String, usize), Vec<Font>>>;
    static CACHE: OnceLock<FontCache> = OnceLock::new();
    let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    let key = (name.to_string(), data.len());

    if let Ok(map) = cache.lock() {
        if let Some(fonts) = map.get(&key) {
            return fonts.clone();
        }
    }

    let fonts: Vec<Font> = Font::iter(Bytes::new(data.to_vec())).collect();

    if let Ok(mut map) = cache.lock() {
        map.insert(key, fonts.clone());
    }

    fonts
}

impl ProjectWorld {
    pub fn new(entrypoint: String, files: HashMap<String, Vec<u8>>, enable_html: bool) -> Self {
        let files = files.into_iter().map(|(name, data)| (name, Bytes::new(data))).collect();
        Self::with_sources(entrypoint, files, enable_html, SourceCache::default())
    }

    pub fn with_sources(entrypoint: String, files: HashMap<String, Bytes>, enable_html: bool, sources: SourceCache) -> Self {
        let main = project_file_id(&entrypoint)
            .unwrap_or_else(|| project_file_id("main.typ").expect("main.typ is a valid path"));

        let downloader = SystemDownloader::new("TypserifDesktop (typst-kit)");
        let packages = SystemPackages::new(downloader);

        let mut fonts = crate::fonts::user::user_fonts();

        let mut sorted_files: Vec<_> = files.iter().collect();
        sorted_files.sort_by_key(|(name, _)| *name);
        for (name, data) in sorted_files {
            let lower = name.to_lowercase();
            if [".ttf", ".otf", ".ttc", ".otc"]
                .iter()
                .any(|ext| lower.ends_with(ext))
            {
                fonts.extend(custom_fonts(name, data));
            }
        }

        let mut book = shared_fonts().book();
        for font in &fonts {
            book.push(font.info().clone());
        }

        let mut library_builder = Library::builder(export_formats()).with_inputs(crate::drive::drawing_inputs::sys_inputs(&files));
        if enable_html {
            library_builder =
                library_builder.with_features([typst::Feature::Html].into_iter().collect());
        }
        let library = library_builder.build();

        Self {
            library: typst::utils::LazyHash::new(library),
            main,
            files,
            sources,
            book: typst::utils::LazyHash::new(book),
            fonts,
            packages,
        }
    }

    fn load_bytes(&self, id: FileId) -> FileResult<Bytes> {
        let path = normalize_path(id.vpath().get_without_slash());

        if let VirtualRoot::Package(package) = id.root() {
            if builtin::is_builtin(package) {
                return builtin::file(package, &path).map(Bytes::new).ok_or_else(|| FileError::NotFound(path.into()));
            }
            let root = match self.packages.obtain(package) {
                Err(_) if server_packages::is_server_package(package) => server_packages::obtain(package),
                found => found.map_err(|error| error.to_string()),
            }
            .map_err(|message| FileError::Other(Some(message.into())))?;
            return root.load(id.vpath());
        }

        self.files
            .get(&path)
            .cloned()
            .ok_or_else(|| FileError::NotFound(path.into()))
    }
}

impl typst_ide::IdeWorld for ProjectWorld {
    fn upcast(&self) -> &dyn World {
        self
    }
}

impl World for ProjectWorld {
    fn library(&self) -> &typst::utils::LazyHash<Library> {
        &self.library
    }

    fn book(&self) -> &typst::utils::LazyHash<FontBook> {
        &self.book
    }

    fn main(&self) -> FileId {
        self.main
    }

    fn source(&self, id: FileId) -> FileResult<Source> {
        let data = self.load_bytes(id)?;
        let text = std::str::from_utf8(&data)
            .map_err(|_| FileError::InvalidUtf8)?;
        let mut sources = self.sources.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        if let Some(source) = sources.get_mut(&id) {
            if source.text() != text {
                source.replace(text);
            }
            return Ok(source.clone());
        }
        let source = Source::new(id, text.to_owned());
        sources.insert(id, source.clone());
        Ok(source)
    }

    fn file(&self, id: FileId) -> FileResult<Bytes> {
        self.load_bytes(id)
    }

    fn font(&self, index: usize) -> Option<Font> {
        let shared = shared_fonts();
        if index < shared.count() {
            return shared.font(index);
        }
        self.fonts.get(index - shared.count()).cloned()
    }

    fn today(&self, offset: Option<Duration>) -> Option<Datetime> {
        let now = chrono::Local::now();
        let date = if let Some(offset) = offset {
            let offset_secs = offset.hours() as i32 * 3600;
            let offset_chrono = chrono::FixedOffset::east_opt(offset_secs)?;
            now.with_timezone(&offset_chrono).date_naive()
        } else {
            now.date_naive()
        };

        Datetime::from_ymd(date.year(), date.month() as u8, date.day() as u8)
    }
}

pub struct OverlayWorld<'a> {
    base: &'a ProjectWorld,
    main: Source,
}

impl ProjectWorld {
    pub fn with_main(&self, path: &str, text: String) -> OverlayWorld<'_> {
        let id = project_file_id(path).unwrap_or(self.main);
        OverlayWorld {
            base: self,
            main: Source::new(id, text),
        }
    }
}

impl World for OverlayWorld<'_> {
    fn library(&self) -> &typst::utils::LazyHash<Library> {
        self.base.library()
    }

    fn book(&self) -> &typst::utils::LazyHash<FontBook> {
        self.base.book()
    }

    fn main(&self) -> FileId {
        self.main.id()
    }

    fn source(&self, id: FileId) -> FileResult<Source> {
        if id == self.main.id() {
            return Ok(self.main.clone());
        }
        self.base.source(id)
    }

    fn file(&self, id: FileId) -> FileResult<Bytes> {
        self.base.file(id)
    }

    fn font(&self, index: usize) -> Option<Font> {
        self.base.font(index)
    }

    fn today(&self, offset: Option<Duration>) -> Option<Datetime> {
        self.base.today(offset)
    }
}
