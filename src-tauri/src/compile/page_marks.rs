use serde::{Deserialize, Serialize};
use typst_layout::PagedDocument;

use crate::compile::page_text::{boxes_in_ranges, SelectionBox};
use crate::compile::preview_caret::{self, Caret};
use crate::compile::world::ProjectWorld;

const MAX_MARKS: usize = 300;

#[derive(Deserialize)]
pub struct MarkRequest {
    id: String,
    from: usize,
    to: usize,
    caret: Option<usize>,
}

#[derive(Serialize)]
pub struct MarkPosition {
    id: String,
    caret: Option<Caret>,
    boxes: Vec<SelectionBox>,
}

pub fn mark_positions(world: &ProjectWorld, document: &PagedDocument, file: &str, mut requests: Vec<MarkRequest>) -> Vec<MarkPosition> {
    requests.truncate(MAX_MARKS);
    let ranges: Vec<(usize, usize)> = requests.iter().map(|request| (request.from, request.to)).collect();
    let boxes = boxes_in_ranges(world, document, file, &ranges);
    requests
        .into_iter()
        .zip(boxes)
        .map(|(request, boxes)| MarkPosition {
            id: request.id,
            caret: request.caret.and_then(|offset| preview_caret::caret(world, document, file, offset)),
            boxes,
        })
        .collect()
}
