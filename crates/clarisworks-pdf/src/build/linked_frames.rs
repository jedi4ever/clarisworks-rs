//! Text that flows through a chain of linked frames: AppleWorks 6 keeps a word-processing
//! body's columns and sections as frames that show zone 1 with link index 0, 1, 2 …
//! (corpus and private files: a page-sized group, zone type 8, of such frames); text boxes
//! can be linked the same way. The text fills the frames in link order, whole paragraphs
//! at a time (a column break starts the next frame); what the chain cannot hold continues
//! on new pages after it, in the page's content area.

use super::PlacedItem;
use crate::layout::{break_paragraph, note_marks, to_text_line, BrokenLine, PageNotes, TextMeasure};
use crate::model::{Rect, RenderItem, TextBlock};
use crate::style::Paragraph;
use std::collections::VecDeque;

/// Allowed rounding when a paragraph just fits.
const EPSILON: f32 = 0.5;

/// Lays out `paragraphs` through `frames` (page, rectangle) in order, line by line (a
/// paragraph taller than its frame continues in the next); leftovers go on the pages after
/// the last frame's page, in `content`.
#[must_use]
pub fn flow_through_frames(
    paragraphs: &[Paragraph],
    frames: &[(usize, Rect)],
    content: Rect,
    measure: &dyn TextMeasure,
) -> Vec<PlacedItem> {
    flow_through_frames_with_notes(paragraphs, frames, content, measure, None)
}

/// Like [`flow_through_frames`], with footnotes at the bottom of `content` on the page of
/// their mark: a frame's text stops above them.
#[must_use]
pub fn flow_through_frames_with_notes(
    paragraphs: &[Paragraph],
    frames: &[(usize, Rect)],
    content: Rect,
    measure: &dyn TextMeasure,
    notes: Option<&mut PageNotes>,
) -> Vec<PlacedItem> {
    let mut flow = LineFlow {
        paragraphs,
        next: 0,
        pending: VecDeque::new(),
        breaks_from: breaks_from(paragraphs),
        frames_left: frames.len(),
        measure,
        notes,
        notes_bottom: content.bottom(),
    };
    let mut items = Vec::new();
    for &(page, rect) in frames {
        flow.fill(page, rect, &mut items);
        flow.frames_left -= 1;
    }
    flow.frames_left = usize::MAX;
    let mut page = frames.iter().map(|(p, _)| p + 1).max().unwrap_or(0);
    while !flow.done() {
        flow.fill(page, content, &mut items);
        page += 1;
    }
    items
}

/// For every paragraph index, how many paragraphs from there on start after a column or
/// section break (one entry more than there are paragraphs).
fn breaks_from(paragraphs: &[Paragraph]) -> Vec<usize> {
    let mut counts = vec![0; paragraphs.len() + 1];
    for (index, paragraph) in paragraphs.iter().enumerate().rev() {
        counts[index] = counts[index + 1] + usize::from(paragraph.column_break_before);
    }
    counts
}

/// Pages (counted from the first) up to the last one holding visible text.
#[must_use]
pub fn pages_with_text(items: &[PlacedItem]) -> usize {
    items
        .iter()
        .filter(|item| match &item.item {
            RenderItem::TextBlock(block) => block
                .lines
                .iter()
                .any(|line| line.segments.iter().any(|s| !s.text.trim().is_empty())),
            _ => false,
        })
        .map(|item| item.page + 1)
        .max()
        .unwrap_or(0)
}

/// The lines still to place: paragraphs from `next` on, and the rest of the current one.
struct LineFlow<'a, 'n> {
    paragraphs: &'a [Paragraph],
    next: usize,
    /// Lines of the paragraph being placed, with its space after once the last is placed.
    pending: VecDeque<BrokenLine>,
    /// Column or section breaks from each paragraph on ([`breaks_from`]).
    breaks_from: Vec<usize>,
    /// Frames of the chain left, the one being filled included.
    frames_left: usize,
    measure: &'a dyn TextMeasure,
    /// Footnotes placed at the page bottom, when the text has them.
    notes: Option<&'a mut PageNotes<'n>>,
    /// Where a page's notes end (the content area's bottom).
    notes_bottom: f32,
}

impl LineFlow<'_, '_> {
    /// The lowest a line with these note marks may reach in `rect` on `page`: the frame's
    /// bottom, or the top of the page's notes (with the marks' notes) when higher.
    fn limit(&self, page: usize, rect: Rect, marks: &[usize]) -> f32 {
        let Some(notes) = self.notes.as_deref() else {
            return rect.bottom();
        };
        let height = notes.height(page) + notes.extra(page, marks);
        if height > 0.0 {
            rect.bottom().min(self.notes_bottom - height)
        } else {
            rect.bottom()
        }
    }

    fn done(&self) -> bool {
        self.pending.is_empty() && self.next >= self.paragraphs.len()
    }

    /// Whether the text left has a column or section break for every frame left: the
    /// author then gave each frame its own text, so a frame that overflows (our fonts run
    /// larger) keeps its text instead of pushing every later column one frame on.
    fn column_break_ahead(&self) -> bool {
        let breaks = self.breaks_from.get(self.next).copied().unwrap_or(0);
        breaks > 0 && breaks + 1 >= self.frames_left
    }

    /// Places lines into one frame until it is full; a frame always takes at least one
    /// line, so the flow ends. A paragraph starting a new page (column break) starts the
    /// next frame.
    fn fill(&mut self, page: usize, rect: Rect, items: &mut Vec<PlacedItem>) {
        let mut lines = Vec::new();
        let mut y = rect.y;
        loop {
            if self.pending.is_empty() {
                let Some(paragraph) = self.paragraphs.get(self.next) else {
                    break;
                };
                let starts_frame = paragraph.page_break_before || paragraph.column_break_before;
                if !lines.is_empty() && starts_frame {
                    break;
                }
                if !lines.is_empty() {
                    y += paragraph.format.space_before;
                }
                self.pending = break_paragraph(paragraph, rect.width, self.measure).into();
                self.next += 1;
            }
            let Some(line) = self.pending.front() else {
                continue;
            };
            let marks = note_marks(line);
            let overflows = y + line.height() > self.limit(page, rect, &marks) + EPSILON;
            if !lines.is_empty() && overflows && !self.column_break_ahead() {
                break;
            }
            lines.push(to_text_line(line, rect.x, y));
            y += line.height();
            if let Some(notes) = self.notes.as_deref_mut().filter(|_| !marks.is_empty()) {
                notes.add(page, &marks, self.notes_bottom - y);
            }
            self.pending.pop_front();
            if self.pending.is_empty() {
                y += self.paragraphs[self.next - 1].format.space_after;
            }
        }
        if !lines.is_empty() {
            let room = Rect {
                height: rect.height.max(y - rect.y),
                ..rect
            };
            items.push(PlacedItem {
                page,
                item: RenderItem::TextBlock(TextBlock { rect: room, lines }),
            });
        }
    }
}

#[cfg(test)]
#[path = "linked_frames_test.rs"]
mod tests;
