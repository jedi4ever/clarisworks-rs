//! The line-by-line fill of a chain of frames (`linked_frames`): paragraph after paragraph,
//! each line placed where the frame has room, beside the page's wrap objects (ADR 0061).

use super::PlacedItem;
use crate::layout::{fit_line, note_marks, to_text_line, LineBreaker, PageNotes, TextMeasure};
use crate::model::{Rect, RenderItem, TextBlock};
use crate::style::Paragraph;

/// Allowed rounding when a paragraph just fits.
const EPSILON: f32 = 0.5;

/// The lines still to place: paragraphs from `next` on, and the rest of the current one.
pub(super) struct LineFlow<'a, 'n> {
    pub paragraphs: &'a [Paragraph],
    pub next: usize,
    /// The paragraph being placed, when one is under way.
    pub breaker: Option<LineBreaker<'a>>,
    /// Column or section breaks from each paragraph on (`frame_breaks::starts_from`).
    pub breaks_from: Vec<usize>,
    /// The frame AppleWorks put each paragraph in, when its saved columns match the frames.
    pub saved_frame: Option<Vec<usize>>,
    /// Index of the frame being filled (frames past the chain count on).
    pub frame_index: usize,
    /// Frames of the chain left, the one being filled included.
    pub frames_left: usize,
    pub measure: &'a dyn TextMeasure,
    /// Footnotes placed at the page bottom, when the text has them.
    pub notes: Option<&'a mut PageNotes<'n>>,
    /// Where a page's notes end (the content area's bottom).
    pub notes_bottom: f32,
    /// Keep-out boxes of the wrap objects, by 0-based page.
    pub obstacles: &'a [(usize, Rect)],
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

    pub fn done(&self) -> bool {
        self.breaker.is_none() && self.next >= self.paragraphs.len()
    }

    /// Whether the text left has a column or section break for every frame left: the
    /// author then gave each frame its own text, so a frame that overflows (our fonts run
    /// larger) keeps its text instead of pushing every later column one frame on.
    fn column_break_ahead(&self) -> bool {
        let breaks = self.breaks_from.get(self.next).copied().unwrap_or(0);
        let saved = self.saved_frame.is_some() && self.frames_left != usize::MAX;
        saved || (breaks > 0 && breaks + 1 >= self.frames_left)
    }

    /// Whether AppleWorks put the next paragraph in a later frame than the current one.
    fn saved_in_later_frame(&self) -> bool {
        self.saved_frame
            .as_ref()
            .and_then(|frames| frames.get(self.next))
            .is_some_and(|&frame| frame > self.frame_index)
    }

    /// Places lines into one frame until it is full; a frame always takes at least one
    /// line, so the flow ends. A paragraph starting a new page (column break) starts the
    /// next frame.
    pub fn fill(&mut self, page: usize, rect: Rect, items: &mut Vec<PlacedItem>) {
        let obstacles: Vec<Rect> = self
            .obstacles
            .iter()
            .filter(|(p, _)| *p == page)
            .map(|&(_, r)| r)
            .collect();
        let mut lines = Vec::new();
        let mut y = rect.y;
        loop {
            if self.breaker.is_none() {
                let Some(paragraph) = self.paragraphs.get(self.next) else {
                    break;
                };
                let later = self.saved_in_later_frame();
                let starts_frame = paragraph.page_break_before || paragraph.column_break_before || later;
                if !lines.is_empty() && starts_frame || later && self.frames_left != usize::MAX {
                    break; // the next frame starts here (AppleWorks may have left this one empty)
                }
                if !lines.is_empty() {
                    y += paragraph.format.space_before;
                }
                self.breaker = Some(LineBreaker::new(paragraph, self.measure));
                self.next += 1;
            }
            let breaker = self.breaker.as_ref().expect("a paragraph is under way");
            let (line, next) = match fit_line(breaker, &obstacles, y, rect.x, rect.width) {
                Ok(fitted) => fitted,
                Err(below) if below + EPSILON < rect.bottom() => {
                    y = below;
                    continue;
                }
                Err(_) => breaker.peek(rect.width), // nothing beside or below: as if free
            };
            let marks = note_marks(&line);
            let overflows = y + line.height() > self.limit(page, rect, &marks) + EPSILON;
            if !lines.is_empty() && overflows && !self.column_break_ahead() {
                break;
            }
            lines.push(to_text_line(&line, rect.x, y));
            y += line.height();
            if let Some(notes) = self.notes.as_deref_mut().filter(|_| !marks.is_empty()) {
                notes.add(page, &marks, self.notes_bottom - y);
            }
            let breaker = self.breaker.as_mut().expect("a paragraph is under way");
            breaker.commit(next);
            if breaker.is_done() {
                self.breaker = None;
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
                item: RenderItem::TextBlock(TextBlock {
                    rect: room,
                    lines,
                    rotation: None,
                }),
            });
        }
    }
}
