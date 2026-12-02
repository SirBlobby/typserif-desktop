use serde::Serialize;
use typst::introspection::PagedPosition;
use typst::layout::{Abs, Point};
use typst::World;
use typst_ide::Jump;
use typst_layout::PagedDocument;

use crate::world::{project_file_id, project_path, ProjectWorld};

#[derive(Serialize)]
pub struct PagePoint {
    pub page: usize,
    pub x: f64,
    pub y: f64,
}

#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum ClickTarget {
    Source { path: String, offset: usize },
    Page(PagePoint),
}

fn page_point(document: &PagedDocument, position: &PagedPosition) -> Option<PagePoint> {
    let size = document.pages().get(position.page.get() - 1)?.frame.size();
    if size.x <= Abs::zero() || size.y <= Abs::zero() {
        return None;
    }
    Some(PagePoint {
        page: position.page.get(),
        x: position.point.x / size.x,
        y: position.point.y / size.y,
    })
}

pub fn cursor_positions(world: &ProjectWorld, document: &PagedDocument, file: &str, utf16_offset: usize) -> Vec<PagePoint> {
    let Some(source) = project_file_id(file).and_then(|id| world.source(id).ok()) else {
        return Vec::new();
    };
    let Some(cursor) = source.lines().utf16_to_byte(utf16_offset) else {
        return Vec::new();
    };
    typst_ide::jump_from_cursor(document, &source, cursor)
        .iter()
        .filter_map(|position| page_point(document, position))
        .collect()
}

pub fn click_target(world: &ProjectWorld, document: &PagedDocument, page: usize, x: f64, y: f64) -> Option<ClickTarget> {
    let size = document.pages().get(page.checked_sub(1)?)?.frame.size();
    let position = PagedPosition {
        page: std::num::NonZeroUsize::new(page)?,
        point: Point::new(size.x * x.clamp(0.0, 1.0), size.y * y.clamp(0.0, 1.0)),
    };
    match typst_ide::jump_from_click(world, document, &position)? {
        Jump::File(id, byte) => {
            let path = project_path(id)?;
            let offset = world.source(id).ok()?.lines().byte_to_utf16(byte)?;
            Some(ClickTarget::Source { path, offset })
        }
        Jump::Position(target) => page_point(document, &target).map(ClickTarget::Page),
        Jump::Url(_) => None,
    }
}
