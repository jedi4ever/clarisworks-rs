//! Text that flows through a chain of linked frames: AppleWorks 6 keeps a word-processing
//! body's columns and sections as frames that show zone 1 with link index 0, 1, 2 …
//! (corpus and private files: a page-sized group, zone type 8, of such frames); text boxes
//! can be linked the same way. The text fills the frames in link order, whole paragraphs
//! at a time (a column break starts the next frame); what the chain cannot hold continues
//! on new pages after it, in the page's content area. A body cut where AppleWorks saved its
//! column starts (ADR 0029) starts each frame at that piece and keeps the frame's lines in
//! it, even when our fonts run taller.

pub use super::frame_breaks::pages_with_text;
use super::frame_breaks::{saved_frames, starts_from};
use super::line_flow::LineFlow;
use super::PlacedItem;
use crate::layout::{PageNotes, TextMeasure};
use crate::model::Rect;
use crate::style::Paragraph;

/// Lays out `paragraphs` through `frames` (page, rectangle) in order, line by line (a
/// paragraph taller than its frame continues in the next); leftovers go on the pages after
/// the last frame's page, in `content` (no notes, no wrap objects: the unit tests' entry).
#[cfg(test)]
#[must_use]
pub fn flow_through_frames(
    paragraphs: &[Paragraph],
    frames: &[(usize, Rect)],
    content: Rect,
    measure: &dyn TextMeasure,
) -> Vec<PlacedItem> {
    flow_through_frames_with_notes(paragraphs, frames, content, measure, None, &[])
}

/// Like [`flow_through_frames`], with footnotes at the bottom of `content` on the page of
/// their mark (a frame's text stops above them) and lines wrapping around the keep-out boxes
/// of the wrap objects, `obstacles` (0-based page, box; ADR 0061).
#[must_use]
pub fn flow_through_frames_with_notes(
    paragraphs: &[Paragraph],
    frames: &[(usize, Rect)],
    content: Rect,
    measure: &dyn TextMeasure,
    notes: Option<&mut PageNotes>,
    obstacles: &[(usize, Rect)],
) -> Vec<PlacedItem> {
    let mut flow = LineFlow {
        paragraphs,
        next: 0,
        breaker: None,
        breaks_from: starts_from(paragraphs, |p| p.column_break_before),
        saved_frame: saved_frames(paragraphs, frames.len()),
        frame_index: 0,
        frames_left: frames.len(),
        measure,
        notes,
        notes_bottom: content.bottom(),
        obstacles,
    };
    let mut items = Vec::new();
    for &(page, rect) in frames {
        flow.fill(page, rect, &mut items);
        flow.frames_left -= 1;
        flow.frame_index += 1;
    }
    flow.frames_left = usize::MAX;
    let mut page = frames.iter().map(|(p, _)| p + 1).max().unwrap_or(0);
    while !flow.done() {
        flow.fill(page, content, &mut items);
        page += 1;
        flow.frame_index += 1;
    }
    items
}

#[cfg(test)]
#[path = "linked_frames_test.rs"]
mod tests;

#[cfg(test)]
#[path = "linked_frames_stored_test.rs"]
mod stored_tests;

#[cfg(test)]
#[path = "linked_frames_flow_test.rs"]
mod flow_tests;
