pub mod commands;
mod errors;
mod install;
mod job;
mod pages;
mod run;

use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;
use std::sync::{Mutex, PoisonError, RwLock};

use crate::compile::compiler::DocumentStats;
use crate::compile::diagnostics::Diagnostic;
use crate::compile::latex;

pub use install::connect;

type Files = HashMap<String, Vec<u8>>;

#[derive(Clone)]
pub struct Engine {
    pub program: PathBuf,
    pub folder: PathBuf,
}

struct LastResult {
    input_hash: String,
    pdf: Vec<u8>,
}

static ENGINE: RwLock<Option<Engine>> = RwLock::new(None);
static LAST_RESULT: Mutex<Option<LastResult>> = Mutex::new(None);

fn engine() -> Option<Engine> {
    ENGINE.read().unwrap_or_else(PoisonError::into_inner).clone()
}

fn set_engine(engine: Option<Engine>) {
    *ENGINE.write().unwrap_or_else(PoisonError::into_inner) = engine;
}

pub fn handles(entrypoint: &str) -> bool {
    latex::is_latex_file(entrypoint) && engine().is_some()
}

fn input_hash(entrypoint: &str, files: &Files) -> String {
    let sorted: BTreeMap<&String, String> = files.iter().map(|(path, bytes)| (path, crate::drive::workspace::content_hash(bytes))).collect();
    crate::drive::workspace::content_hash(format!("{entrypoint}\n{sorted:?}").as_bytes())
}

pub fn compile_to_pdf(entrypoint: &str, files: &Files) -> Result<Vec<u8>, Vec<Diagnostic>> {
    let engine = engine().ok_or_else(|| vec![Diagnostic::error("The LaTeX engine is not installed".to_string())])?;
    let mut last_result = LAST_RESULT.lock().unwrap_or_else(PoisonError::into_inner);
    let input_hash = input_hash(entrypoint, files);
    if let Some(last) = last_result.as_ref().filter(|last| last.input_hash == input_hash) {
        return Ok(last.pdf.clone());
    }
    let pdf = run::compile(&engine, entrypoint, files)?;
    *last_result = Some(LastResult { input_hash, pdf: pdf.clone() });
    Ok(pdf)
}

pub fn typst_input(entrypoint: String, files: Files) -> Result<(String, Files), Vec<Diagnostic>> {
    if !handles(&entrypoint) {
        return Ok(latex::with_generated_entrypoint(entrypoint, files));
    }
    let pdf = compile_to_pdf(&entrypoint, &files)?;
    pages::typst_pages(pdf).map_err(|message| vec![Diagnostic::error(message)])
}

pub fn source_stats(entrypoint: &str, files: &Files) -> Option<DocumentStats> {
    handles(entrypoint).then(|| pages::source_stats(entrypoint, files))
}
