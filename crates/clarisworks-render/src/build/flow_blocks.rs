//! The reading-order blocks flowed down the pages: paragraphs (their footnotes at the page
//! bottom), media, then notes no mark cites; the flowed lines grouped into one text block
//! per page.

use super::pictures::{fitted_size, image_or_placeholder};
use super::reading_order::FlowBlock;
use super::PlacedItem;
use crate::layout::{flow_paragraphs, flow_paragraphs_with_notes, PageCursor, PageNotes, TextMeasure};
use crate::model::{Rect, RenderItem, TextBlock, TextLine};

/// Space above media and above the notes.
const BLOCK_GAP: f32 = 6.0;

/// Flows the reading-order blocks down the pages.
pub fn flow_blocks(
    blocks: Vec<FlowBlock>,
    measure: &dyn TextMeasure,
    cursor: &mut PageCursor,
    notes: &mut PageNotes,
) -> Vec<PlacedItem> {
    let area = cursor.area();
    let mut lines: Vec<(usize, TextLine)> = Vec::new();
    let mut media = Vec::new();
    for block in blocks {
        match block {
            FlowBlock::Paragraph(paragraph) => {
                let paragraphs = [paragraph];
                lines.extend(flow_paragraphs_with_notes(
                    &paragraphs,
                    measure,
                    cursor,
                    Some(notes),
                ));
            }
            FlowBlock::Notes(notes) => {
                cursor.skip(BLOCK_GAP * 2.0);
                for note in notes {
                    lines.extend(flow_paragraphs(&note, measure, cursor));
                }
            }
            FlowBlock::Media(block) => {
                let (width, height) = fitted_size(&block, area);
                if !cursor.at_page_top() {
                    cursor.skip(BLOCK_GAP);
                }
                let (page, y) = cursor.reserve(height);
                let rect = Rect {
                    x: area.x,
                    y,
                    width,
                    height,
                };
                media.push(PlacedItem {
                    page,
                    item: image_or_placeholder(block.image, rect),
                });
            }
        }
    }
    let mut placed = body_blocks(lines, area);
    placed.extend(media);
    placed
}

/// Groups flowed lines into one text block per page.
fn body_blocks(lines: Vec<(usize, TextLine)>, content: Rect) -> Vec<PlacedItem> {
    let mut placed: Vec<PlacedItem> = Vec::new();
    for (page, line) in lines {
        match placed.last_mut() {
            Some(PlacedItem {
                page: last,
                item: RenderItem::TextBlock(block),
            }) if *last == page => block.lines.push(line),
            _ => placed.push(PlacedItem {
                page,
                item: RenderItem::TextBlock(TextBlock {
                    rect: content,
                    lines: vec![line],
                    rotation: None,
                }),
            }),
        }
    }
    placed
}
