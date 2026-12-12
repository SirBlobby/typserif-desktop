use serde::Serialize;
use typst::layout::{Abs, Frame, FrameItem, Point, Transform};
use typst::syntax::{LinkedNode, Side, Source, Span, SyntaxKind};
use typst::World;
use typst_layout::PagedDocument;

use crate::compile::world::{project_file_id, ProjectWorld};

const CARET_ASCENT: f64 = 0.8;
const NEW_LINE_DISTANCE: f64 = 1.6;
const MAX_LEAVES_BACK: usize = 200;
const EMPTY_PAGE_CARET_X: f64 = 0.119;
const EMPTY_PAGE_CARET_Y: f64 = 0.084;
const EMPTY_PAGE_CARET_PT: f64 = 11.0;

#[derive(Serialize)]
pub struct Caret {
    pub page: usize,
    pub x: f64,
    pub y: f64,
    pub height: f64,
}

struct CaretHit {
    end: usize,
    page: usize,
    point: Point,
    font_size: Abs,
}

struct CaretSearch {
    span: Span,
    within: usize,
    best: Option<CaretHit>,
}

fn is_text(node: &LinkedNode) -> bool {
    matches!(node.kind(), SyntaxKind::Text | SyntaxKind::MathText)
}

pub fn is_editable_markup(kind: SyntaxKind) -> bool {
    matches!(
        kind,
        SyntaxKind::Text
            | SyntaxKind::MathText
            | SyntaxKind::SpaceNoNewline
            | SyntaxKind::SpaceWithNewline
            | SyntaxKind::SmartQuote
            | SyntaxKind::Escape
            | SyntaxKind::Shorthand
            | SyntaxKind::Linebreak
            | SyntaxKind::Parbreak
    )
}

fn text_leaf_at(root: &LinkedNode, cursor: usize) -> Option<(Span, usize)> {
    let node = root
        .leaf_at(cursor, Side::Before)
        .filter(is_text)
        .or_else(|| root.leaf_at(cursor, Side::After).filter(is_text))?;
    Some((node.span(), cursor.saturating_sub(node.offset())))
}

fn is_in_markup(leaf: &LinkedNode) -> bool {
    let mut kind = leaf.kind();
    let mut ancestor = leaf.parent();
    while kind != SyntaxKind::Markup {
        let Some(parent) = ancestor else {
            return false;
        };
        kind = parent.kind();
        let is_formatting = matches!(
            kind,
            SyntaxKind::Markup
                | SyntaxKind::Strong
                | SyntaxKind::Emph
                | SyntaxKind::Heading
                | SyntaxKind::ListItem
                | SyntaxKind::EnumItem
                | SyntaxKind::TermItem
        );
        if !is_formatting {
            return false;
        }
        ancestor = parent.parent();
    }
    true
}

impl CaretSearch {
    fn visit(&mut self, frame: &Frame, transform: Transform, page: usize) -> bool {
        for &(position, ref item) in frame.items() {
            match item {
                FrameItem::Group(group) => {
                    let inner = transform.pre_concat(Transform::translate(position.x, position.y)).pre_concat(group.transform);
                    if self.visit(&group.frame, inner, page) {
                        return true;
                    }
                }
                FrameItem::Text(text) => {
                    let mut x = position.x;
                    for glyph in &text.glyphs {
                        let advance = glyph.x_advance.at(text.size);
                        if glyph.span.0 == self.span {
                            let start = usize::from(glyph.span.1);
                            let end = start + glyph.range().len().max(1);
                            let is_exact = start <= self.within && self.within < end;
                            let is_closest = self.within >= end && self.best.as_ref().is_none_or(|hit| end >= hit.end);
                            if is_exact || is_closest {
                                let caret_x = if is_exact { x } else { x + advance };
                                let point = Point::new(caret_x, position.y).transform(transform);
                                self.best = Some(CaretHit { end, page, point, font_size: text.size });
                            }
                            if is_exact {
                                return true;
                            }
                        }
                        x += advance;
                    }
                }
                _ => {}
            }
        }
        false
    }
}

fn caret_hit(document: &PagedDocument, span: Span, within: usize) -> Option<CaretHit> {
    let mut search = CaretSearch { span, within, best: None };
    for (index, page) in document.pages().iter().enumerate() {
        if search.visit(&page.frame, Transform::identity(), index + 1) {
            break;
        }
    }
    search.best
}

fn caret_after_previous_text(document: &PagedDocument, source: &Source, root: &LinkedNode, cursor: usize) -> Option<CaretHit> {
    let mut leaf = root.leaf_at(cursor, Side::Before)?;
    for _ in 0..MAX_LEAVES_BACK {
        let range = leaf.range();
        if is_text(&leaf) && range.end <= cursor {
            if let Some(mut hit) = caret_hit(document, leaf.span(), range.len()) {
                let between = &source.text()[range.end..cursor];
                let line_breaks = between.matches('\n').count();
                let starts_new_line = line_breaks >= 2 || (line_breaks == 1 && !between.trim().is_empty());
                if starts_new_line {
                    if let Some(start) = caret_hit(document, leaf.span(), 0) {
                        hit.point.x = start.point.x;
                    }
                    hit.point.y += hit.font_size * NEW_LINE_DISTANCE;
                }
                return Some(hit);
            }
        }
        leaf = leaf.prev_leaf()?;
    }
    None
}

fn empty_page_caret(document: &PagedDocument) -> Option<Caret> {
    let height = document.pages().first()?.frame.size().y;
    if height <= Abs::zero() {
        return None;
    }
    Some(Caret { page: 1, x: EMPTY_PAGE_CARET_X, y: EMPTY_PAGE_CARET_Y, height: Abs::pt(EMPTY_PAGE_CARET_PT) / height })
}

pub fn caret(world: &ProjectWorld, document: &PagedDocument, file: &str, utf16_offset: usize) -> Option<Caret> {
    let source = world.source(project_file_id(file)?).ok()?;
    let cursor = source.lines().utf16_to_byte(utf16_offset)?;
    let root = LinkedNode::new(source.root());
    let hit = match text_leaf_at(&root, cursor).and_then(|(span, within)| caret_hit(document, span, within)) {
        Some(hit) => hit,
        None => {
            let sides = [Side::Before, Side::After];
            if !source.text().is_empty() && !sides.iter().any(|side| root.leaf_at(cursor, *side).is_some_and(|leaf| is_in_markup(&leaf))) {
                return None;
            }
            match caret_after_previous_text(document, &source, &root, cursor) {
                Some(hit) => hit,
                None => return empty_page_caret(document),
            }
        }
    };
    let size = document.pages().get(hit.page - 1)?.frame.size();
    if size.x <= Abs::zero() || size.y <= Abs::zero() {
        return None;
    }
    let top = hit.point.y - hit.font_size * CARET_ASCENT;
    Some(Caret { page: hit.page, x: hit.point.x / size.x, y: top / size.y, height: hit.font_size / size.y })
}
