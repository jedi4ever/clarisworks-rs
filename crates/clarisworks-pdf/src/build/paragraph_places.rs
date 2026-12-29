//! Where each body paragraph lands: the PDF body flow (page geometry, wrap objects) run
//! without drawing, for writers that keep the reading order but put page-anchored pictures
//! next to the text around them (the Markdown writer, ADR 0028).

use super::{frame_paragraphs, hooks, wrap_objects};
use crate::layout::{flow_paragraphs, PageCursor, TextMeasure};
use clarisworks::{Document, Encoding, TextFrame};

/// For each paragraph of `frame` flowed as the body: the 0-based page and the top (points
/// from the paper's top edge) of its first line; `None` for a paragraph without lines.
#[must_use]
pub fn body_paragraph_places(
    doc: &Document,
    frame: &TextFrame,
    encoding: Encoding,
    measure: &dyn TextMeasure,
) -> Vec<Option<(usize, f32)>> {
    let geometry = hooks::page_geometry(doc);
    let mut cursor = PageCursor::new(geometry.content);
    cursor.set_obstacles(wrap_objects::body_obstacles(doc));
    frame_paragraphs(doc, frame, encoding)
        .iter()
        .map(|paragraph| {
            let lines = flow_paragraphs(std::slice::from_ref(paragraph), measure, &mut cursor);
            lines.first().map(|(page, line)| {
                let size = line.segments.iter().map(|s| s.style.size).fold(0.0, f32::max);
                (*page, line.baseline - size)
            })
        })
        .collect()
}
