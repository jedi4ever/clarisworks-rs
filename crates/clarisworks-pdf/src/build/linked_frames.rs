//! Text that flows through a chain of linked frames: AppleWorks 6 keeps a word-processing
//! body's columns and sections as frames that show zone 1 with link index 0, 1, 2 …
//! (corpus and private files: a page-sized group, zone type 8, of such frames); text boxes
//! can be linked the same way. The text fills the frames in link order, whole paragraphs
//! at a time (a column break starts the next frame); what the chain cannot hold continues
//! on new pages after it, in the page's content area.

use super::PlacedItem;
use crate::layout::{break_paragraph, lay_out_block, TextMeasure};
use crate::model::{Rect, RenderItem};
use crate::style::Paragraph;

/// Allowed rounding when a paragraph just fits.
const EPSILON: f32 = 0.5;

/// Lays out `paragraphs` through `frames` (page, rectangle) in order; leftovers go on
/// the pages after the last frame's page, in `content`.
#[must_use]
pub fn flow_through_frames(
    paragraphs: &[Paragraph],
    frames: &[(usize, Rect)],
    content: Rect,
    measure: &dyn TextMeasure,
) -> Vec<PlacedItem> {
    let mut items = Vec::new();
    let mut next = 0;
    for &(page, rect) in frames {
        next = fill(paragraphs, next, page, rect, measure, &mut items);
    }
    let mut page = frames.iter().map(|(p, _)| p + 1).max().unwrap_or(0);
    while next < paragraphs.len() {
        next = fill(paragraphs, next, page, content, measure, &mut items);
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

/// Places paragraphs from `first` into one frame; returns the first one left over.
/// A frame always takes at least one paragraph, so the flow ends.
fn fill(
    paragraphs: &[Paragraph],
    first: usize,
    page: usize,
    rect: Rect,
    measure: &dyn TextMeasure,
    items: &mut Vec<PlacedItem>,
) -> usize {
    let mut used = 0.0;
    let mut next = first;
    while let Some(paragraph) = paragraphs.get(next) {
        let taken = next > first;
        if taken && paragraph.page_break_before {
            break;
        }
        let before = if taken { paragraph.format.space_before } else { 0.0 };
        let lines: f32 = break_paragraph(paragraph, rect.width, measure)
            .iter()
            .map(crate::layout::BrokenLine::height)
            .sum();
        let height = before + lines + paragraph.format.space_after;
        if taken && used + height > rect.height + EPSILON {
            break;
        }
        used += height;
        next += 1;
    }
    let room = Rect {
        height: rect.height.max(used),
        ..rect
    };
    let block = lay_out_block(room, &paragraphs[first..next], measure);
    if !block.lines.is_empty() {
        items.push(PlacedItem {
            page,
            item: RenderItem::TextBlock(block),
        });
    }
    next
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::fake::HalfEm;
    use crate::style::{StyledText, TextStyle};

    fn paragraph(text: &str) -> Paragraph {
        Paragraph {
            runs: vec![StyledText {
                text: text.into(),
                style: TextStyle {
                    size: 10.0,
                    ..TextStyle::default()
                },
            }],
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
    fn a_column_break_starts_the_next_frame() {
        let mut second = paragraph("b");
        second.page_break_before = true;
        let paragraphs = [paragraph("a"), second];
        let frames = [(0, rect(0.0, 500.0)), (0, rect(200.0, 500.0))];
        let items = flow_through_frames(&paragraphs, &frames, rect(0.0, 500.0), &HalfEm);
        assert_eq!(items.len(), 2);
    }
}
