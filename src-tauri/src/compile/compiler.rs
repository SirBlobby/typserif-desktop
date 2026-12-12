use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use typst::diag::Warned;
use typst::format::Complete;
use typst::layout::{Abs, Frame, FrameItem};
use typst::model::Document;
use typst_html::{HtmlDocument, HtmlOptions};
use typst_layout::PagedDocument;
use typst_pdf::{pdf, PdfOptions};
use typst_render::{render, PngFormat, RenderOptions};
use typst_svg::{SvgFormat, SvgOptions};

use crate::compile::diagnostics::{self, Diagnostic};
use crate::compile::latex;
use crate::compile::speaker_notes::{self, Note};
use crate::compile::tectonic;
use crate::compile::world::ProjectWorld;

const PAGE_GAP_PT: f64 = 10.0;

#[derive(Serialize, Deserialize, Clone)]
pub struct DocumentStats {
    pub pages: usize,
    pub words: usize,
    pub characters: usize,
}

#[derive(Serialize)]
pub struct CompileResult {
    pub pages: Vec<String>,
    pub stats: DocumentStats,
    pub diagnostics: Vec<Diagnostic>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notes: Option<Vec<Option<Note>>>,
}

fn extract_frame_text(frame: &Frame, text: &mut String) {
    for (_, item) in frame.items() {
        match item {
            FrameItem::Text(text_item) => {
                text.push_str(&text_item.text);
                text.push(' ');
            }
            FrameItem::Group(group) => extract_frame_text(&group.frame, text),
            _ => {}
        }
    }
}

pub(crate) fn extract_stats(document: &PagedDocument) -> DocumentStats {
    let mut text = String::new();
    for page in document.pages() {
        extract_frame_text(&page.frame, &mut text);
    }

    DocumentStats {
        pages: document.pages().len(),
        words: text.split_whitespace().count(),
        characters: text.chars().filter(|c| !c.is_whitespace()).count(),
    }
}

pub(crate) fn svg_options(document: &PagedDocument) -> SvgOptions<Complete> {
    let requested: SvgOptions = SvgOptions::default();
    requested.resolve(document.options().get::<SvgFormat>())
}

fn png_options(document: &PagedDocument) -> RenderOptions<Complete> {
    let requested: RenderOptions = RenderOptions::default();
    requested.resolve(document.options().get::<PngFormat>())
}

fn prepared_world(
    entrypoint: String,
    files: HashMap<String, Vec<u8>>,
    enable_html: bool,
) -> (ProjectWorld, bool) {
    let generated = latex::is_latex_file(&entrypoint);
    let (entrypoint, files) = latex::with_generated_entrypoint(entrypoint, files);
    (ProjectWorld::new(entrypoint, files, enable_html), !generated)
}

pub fn compile_to_svg(
    entrypoint: String,
    files: HashMap<String, Vec<u8>>,
) -> Result<CompileResult, Vec<Diagnostic>> {
    let (world, locatable) = prepared_world(entrypoint, files, false);

    match typst::compile::<PagedDocument>(&world) {
        Warned {
            output: Ok(document),
            warnings,
        } => {
            let options = svg_options(&document);
            let pages = document
                .pages()
                .iter()
                .map(|page| typst_svg::svg(page, &options))
                .collect();

            Ok(CompileResult {
                pages,
                stats: extract_stats(&document),
                diagnostics: diagnostics::collect(&world, locatable, warnings),
                notes: speaker_notes::page_notes(&world, &document),
            })
        }
        Warned {
            output: Err(errors),
            warnings: _,
        } => Err(diagnostics::collect(&world, locatable, errors)),
    }
}

fn exported_world(
    entrypoint: String,
    files: HashMap<String, Vec<u8>>,
) -> Result<(ProjectWorld, bool), Vec<Diagnostic>> {
    let generated = latex::is_latex_file(&entrypoint);
    let (entrypoint, files) = tectonic::typst_input(entrypoint, files)?;
    Ok((ProjectWorld::new(entrypoint, files, false), !generated))
}

pub fn export_pdf(
    entrypoint: String,
    files: HashMap<String, Vec<u8>>,
) -> Result<Vec<u8>, Vec<Diagnostic>> {
    if tectonic::handles(&entrypoint) {
        return tectonic::compile_to_pdf(&entrypoint, &files);
    }
    let (world, locatable) = prepared_world(entrypoint, files, false);

    match typst::compile::<PagedDocument>(&world) {
        Warned {
            output: Ok(document),
            warnings: _,
        } => pdf(&document, &PdfOptions::default()).output.map_err(|errors| {
            diagnostics::collect(&world, locatable, errors)
        }),
        Warned {
            output: Err(errors),
            warnings: _,
        } => Err(diagnostics::collect(&world, locatable, errors)),
    }
}

pub fn export_png(
    entrypoint: String,
    files: HashMap<String, Vec<u8>>,
) -> Result<Vec<u8>, Vec<Diagnostic>> {
    let (world, locatable) = exported_world(entrypoint, files)?;

    match typst::compile::<PagedDocument>(&world) {
        Warned {
            output: Ok(document),
            warnings: _,
        } => {
            let options = png_options(&document);
            match document.pages().first() {
                Some(page) => Ok(render(page, &options).encode_png().unwrap_or_default()),
                None => Ok(Vec::new()),
            }
        }
        Warned {
            output: Err(errors),
            warnings: _,
        } => Err(diagnostics::collect(&world, locatable, errors)),
    }
}

pub fn export_svg(
    entrypoint: String,
    files: HashMap<String, Vec<u8>>,
) -> Result<Vec<u8>, Vec<Diagnostic>> {
    let (world, locatable) = exported_world(entrypoint, files)?;

    match typst::compile::<PagedDocument>(&world) {
        Warned {
            output: Ok(document),
            warnings: _,
        } => Ok(typst_svg::svg_merged(&document, &SvgOptions::default(), Abs::pt(PAGE_GAP_PT))
            .into_bytes()),
        Warned {
            output: Err(errors),
            warnings: _,
        } => Err(diagnostics::collect(&world, locatable, errors)),
    }
}

pub fn export_html(
    entrypoint: String,
    files: HashMap<String, Vec<u8>>,
) -> Result<Vec<u8>, Vec<Diagnostic>> {
    let (world, locatable) = prepared_world(entrypoint, files, true);

    let document = match typst::compile::<HtmlDocument>(&world) {
        Warned {
            output: Ok(document),
            warnings: _,
        } => document,
        Warned {
            output: Err(errors),
            warnings: _,
        } => return Err(diagnostics::collect(&world, locatable, errors)),
    };

    typst_html::html(&document, &HtmlOptions::default())
        .map(|html| html.into_bytes())
        .map_err(|errors| diagnostics::collect(&world, locatable, errors))
}
