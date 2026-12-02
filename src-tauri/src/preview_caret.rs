use serde::Serialize;
use typst::layout::{Abs, Frame, FrameItem, Point, Transform};
use typst::syntax::{LinkedNode, Side, Span, SyntaxKind};
use typst::World;
use typst_layout::PagedDocument;

use crate::world::{project_file_id, ProjectWorld};

const CARET_ASCENT: f64 = 0.8;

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

pub fn caret(world: &ProjectWorld, document: &PagedDocument, file: &str, utf16_offset: usize) -> Option<Caret> {
    let source = world.source(project_file_id(file)?).ok()?;
    let cursor = source.lines().utf16_to_byte(utf16_offset)?;
    let (span, within) = text_leaf_at(&LinkedNode::new(source.root()), cursor)?;
    let mut search = CaretSearch { span, within, best: None };
    for (index, page) in document.pages().iter().enumerate() {
        if search.visit(&page.frame, Transform::identity(), index + 1) {
            break;
        }
    }
    let hit = search.best?;
    let size = document.pages().get(hit.page - 1)?.frame.size();
    if size.x <= Abs::zero() || size.y <= Abs::zero() {
        return None;
    }
    let top = hit.point.y - hit.font_size * CARET_ASCENT;
    Some(Caret { page: hit.page, x: hit.point.x / size.x, y: top / size.y, height: hit.font_size / size.y })
}
