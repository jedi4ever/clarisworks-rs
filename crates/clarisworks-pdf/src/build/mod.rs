//! From a parsed [`Document`] to pages of placed items ([`RenderPage`]).
//!
//! Order of work: page geometry; the reading order ([`reading_order`]) flowed over pages
//! (paragraphs, media, then notes); placed frames, tables and bitmaps from the hooks; header
//! and footer on every page.

mod frames;
pub mod hooks;
mod pictures;
mod reading_order;
mod shapes;
mod text_runs;

pub use hooks::PageGeometry;
pub use pictures::{decode_pict, fitted_size, image_or_placeholder, picture_item};
pub use reading_order::{reading_order, FlowBlock, FlowDoc, MediaBlock};
pub use text_runs::{frame_paragraphs, run_style};

use crate::layout::{flow_paragraphs, lay_out_block, PageCursor, TextMeasure};
use crate::model::{Rect, RenderItem, RenderPage, TextBlock, TextLine};
use clarisworks::{Document, Encoding, FramePosition, TextFrame};

/// Space above media and above the notes.
const BLOCK_GAP: f32 = 6.0;

/// An item and the page (0-based) it goes on.
#[derive(Debug, Clone, PartialEq)]
pub struct PlacedItem {
    pub page: usize,
    pub item: RenderItem,
}

/// Lays the document out on pages, measuring text with `measure`.
#[must_use]
pub fn build_pages_with(doc: &Document, encoding: Encoding, measure: &dyn TextMeasure) -> Vec<RenderPage> {
    let geometry = hooks::page_geometry(doc);
    let mut cursor = PageCursor::new(geometry.content);
    // Placed frames and shapes first: page-anchored graphics sit behind the body text.
    let mut placed = hooks::placed_items(doc, encoding, &geometry, measure);
    placed.extend(flow_blocks(
        reading_order(doc, encoding).blocks,
        measure,
        &mut cursor,
    ));
    placed.extend(hooks::table_items(doc, encoding, &geometry, measure));
    placed.extend(hooks::bitmap_items(doc, &geometry));

    let page_count = placed
        .iter()
        .map(|p| p.page + 1)
        .fold(cursor.page_count(), usize::max);
    let mut pages: Vec<RenderPage> = (0..page_count)
        .map(|_| RenderPage {
            size: geometry.size,
            items: Vec::new(),
        })
        .collect();
    for PlacedItem { page, item } in placed {
        pages[page].items.push(item);
    }
    let (header_rect, footer_rect) = hooks::header_footer_rects(doc, &geometry);
    for (position, rect) in [
        (FramePosition::Header, header_rect),
        (FramePosition::Footer, footer_rect),
    ] {
        if let Some(frame) = doc.text_frames.iter().find(|f| f.position == position) {
            let block = frame_block(doc, frame, rect, encoding, measure);
            for page in &mut pages {
                page.items.push(RenderItem::TextBlock(block.clone()));
            }
        }
    }
    pages
}

/// One text frame laid out inside `rect` (text boxes, headers, footers, cells).
#[must_use]
pub fn frame_block(
    doc: &Document,
    frame: &TextFrame,
    rect: Rect,
    encoding: Encoding,
    measure: &dyn TextMeasure,
) -> TextBlock {
    lay_out_block(rect, &frame_paragraphs(doc, frame, encoding), measure)
}

/// Flows the reading-order blocks down the pages.
fn flow_blocks(
    blocks: Vec<FlowBlock>,
    measure: &dyn TextMeasure,
    cursor: &mut PageCursor,
) -> Vec<PlacedItem> {
    let area = cursor.area();
    let mut lines: Vec<(usize, TextLine)> = Vec::new();
    let mut media = Vec::new();
    for block in blocks {
        match block {
            FlowBlock::Paragraph(paragraph) => lines.extend(flow_paragraphs(&[paragraph], measure, cursor)),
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
                }),
            }),
        }
    }
    placed
}
