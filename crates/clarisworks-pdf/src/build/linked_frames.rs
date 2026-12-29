//! Text that flows through a chain of linked frames: AppleWorks 6 keeps a word-processing
//! body's columns and sections as frames that show zone 1 with link index 0, 1, 2 …
//! (corpus and private files: a page-sized group, zone type 8, of such frames); text boxes
//! can be linked the same way. The text fills the frames in link order, whole paragraphs
//! at a time (a column break starts the next frame); what the chain cannot hold continues
//! on new pages after it, in the page's content area.

use super::PlacedItem;
use crate::layout::{break_paragraph, to_text_line, BrokenLine, TextMeasure};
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
    let mut flow = LineFlow {
        paragraphs,
        next: 0,
        pending: VecDeque::new(),
        measure,
    };
    let mut items = Vec::new();
    for &(page, rect) in frames {
        flow.fill(page, rect, &mut items);
    }
    let mut page = frames.iter().map(|(p, _)| p + 1).max().unwrap_or(0);
    while !flow.done() {
        flow.fill(page, content, &mut items);
        page += 1;
    }
    items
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
struct LineFlow<'a> {
    paragraphs: &'a [Paragraph],
    next: usize,
    /// Lines of the paragraph being placed, with its space after once the last is placed.
    pending: VecDeque<BrokenLine>,
    measure: &'a dyn TextMeasure,
}

impl LineFlow<'_> {
    fn done(&self) -> bool {
        self.pending.is_empty() && self.next >= self.paragraphs.len()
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
                if !lines.is_empty() && paragraph.page_break_before {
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
            if !lines.is_empty() && y + line.height() > rect.bottom() + EPSILON {
                break;
            }
            lines.push(to_text_line(line, rect.x, y));
            y += line.height();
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
mod tests {
    use super::*;
    use crate::layout::fake::HalfEm;
    use crate::style::{StyledText, TextStyle};

    fn paragraph(text: &str) -> Paragraph {
        Paragraph {
            runs: vec![StyledText::plain(
                text,
                TextStyle {
                    size: 10.0,
                    ..TextStyle::default()
                },
            )],
            ..Paragraph::default()
        }
    }

    fn rect(x: f32, height: f32) -> Rect {
        Rect {
            x,
            y: 0.0,
            width: 100.0,
            height,
        }
    }

    #[test]
    fn fills_frames_in_order_then_new_pages() {
        let paragraphs: Vec<Paragraph> = (0..5).map(|i| paragraph(&format!("p{i}"))).collect();
        let line = break_paragraph(&paragraphs[0], 100.0, &HalfEm)[0].height();
        let frames = [(0, rect(0.0, line * 2.0)), (0, rect(200.0, line))];
        let items = flow_through_frames(&paragraphs, &frames, rect(0.0, line), &HalfEm);
        let placed: Vec<(usize, usize, f32)> = items
            .iter()
            .map(|p| match &p.item {
                RenderItem::TextBlock(b) => (p.page, b.lines.len(), b.rect.x),
                _ => unreachable!(),
            })
            .collect();
        assert_eq!(placed, [(0, 2, 0.0), (0, 1, 200.0), (1, 1, 0.0), (2, 1, 0.0)]);
    }

    #[test]
    fn a_paragraph_taller_than_its_frame_continues_in_the_next() {
        let words = "aaaaaaaaaaaaaaaaaaa ".repeat(3);
        let paragraphs = [paragraph(words.trim_end())];
        let line = break_paragraph(&paragraphs[0], 100.0, &HalfEm)[0].height();
        let frames = [(0, rect(0.0, line * 1.5)), (1, rect(0.0, line * 2.0))];
        let items = flow_through_frames(&paragraphs, &frames, rect(0.0, line), &HalfEm);
        let placed: Vec<(usize, usize)> = items
            .iter()
            .map(|p| match &p.item {
                RenderItem::TextBlock(b) => (p.page, b.lines.len()),
                _ => unreachable!(),
            })
            .collect();
        assert_eq!(placed, [(0, 1), (1, 2)]);
    }

    #[test]
    fn a_column_break_starts_the_next_frame() {
        let mut second = paragraph("b");
        second.page_break_before = true;
        let paragraphs = [paragraph("a"), second];
        let frames = [(0, rect(0.0, 500.0)), (0, rect(200.0, 500.0))];
        let items = flow_through_frames(&paragraphs, &frames, rect(0.0, 500.0), &HalfEm);
        assert_eq!(items.len(), 2);
    }
}
