//! From a parsed [`Document`] to pages of placed items ([`RenderPage`]).
//!
//! Order of work: page geometry; the reading order ([`reading_order`]) flowed over pages
//! (paragraphs, media, then notes); placed frames, tables and bitmaps from the hooks; header
//! and footer on every page.

mod arrows;
mod bitmaps;
mod frame_items;
mod frames;
mod gradient_fill;
pub mod hooks;
mod inline_objects;
mod linked_frames;
mod page_setup;
mod picture_cache;
mod pictures;
mod reading_order;
mod ruler_format;
mod run_font;
mod sections;
mod shapes;
mod table_cells;
pub mod table_grid;
mod table_layout;
mod text_runs;
mod tokens;
mod wrap_objects;

pub use hooks::{PageGeometry, PageNumbers};
pub use page_setup::geometry_from_setup;
pub use pictures::{decode_pict, decode_picture, fitted_size, image_or_placeholder, picture_item};
pub use reading_order::{reading_order, FlowBlock, FlowDoc, MediaBlock};
pub use ruler_format::{format_from_ruler, ruler_at};
pub use text_runs::{frame_paragraphs, frame_paragraphs_on_page, run_style};

use crate::layout::{flow_paragraphs, lay_out_block, PageCursor, TextMeasure};
use crate::model::{Rect, RenderItem, RenderPage, TextBlock, TextLine};
use clarisworks::{Document, Encoding, TextFrame};

/// Space above media and above the notes.
const BLOCK_GAP: f32 = 6.0;

/// An item and the page (0-based) it goes on.
#[derive(Debug, Clone, PartialEq)]
pub struct PlacedItem {
    pub page: usize,
    pub item: RenderItem,
}

/// Lays the document out on pages, measuring text with `measure`; each picture is
/// decoded once however often it is placed.
#[must_use]
pub fn build_pages_with(doc: &Document, encoding: Encoding, measure: &dyn TextMeasure) -> Vec<RenderPage> {
    picture_cache::with_picture_cache(|| lay_out_pages(doc, encoding, measure))
}

fn lay_out_pages(doc: &Document, encoding: Encoding, measure: &dyn TextMeasure) -> Vec<RenderPage> {
    let geometry = hooks::page_geometry(doc);
    // A spreadsheet or database document's table comes first; text that flows (frames no
    // layout places yet) continues after it.
    let tables = hooks::table_items(doc, encoding, &geometry, measure);
    let table_pages = tables.iter().map(|p| p.page + 1).max().unwrap_or(0);
    let mut cursor = PageCursor::new(geometry.content);
    cursor.set_obstacles(wrap_objects::body_obstacles(doc));
    // Placed frames and shapes go first: page-anchored graphics sit behind the body text.
    let mut placed = hooks::placed_items(doc, encoding, &geometry, measure);
    let mut flowed = flow_blocks(reading_order(doc, encoding).blocks, measure, &mut cursor);
    // A body laid out in its frames (AppleWorks 6 columns): what still flows (pictures,
    // notes) starts after the pages its text fills (none for an empty body).
    let after_frames = if doc.main_text_frame().is_some() && hooks::body_frames(doc).is_empty() {
        frames::body_chain_pages(doc, encoding, geometry.content, measure)
    } else {
        0
    };
    let shift = table_pages + after_frames;
    let mut flowed_pages = cursor.page_count();
    if shift > 0 {
        flowed_pages = if flowed.is_empty() {
            0
        } else {
            flowed_pages + shift
        };
        for item in &mut flowed {
            item.page += shift;
        }
    }
    placed.extend(flowed);
    placed.extend(tables);
    placed.extend(hooks::bitmap_items(doc, &geometry));

    let page_count = placed
        .iter()
        .map(|p| p.page + 1)
        .fold(flowed_pages.max(1), usize::max);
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
    let (header, footer) = hooks::header_footer_frames(doc);
    let boxes: Vec<(&TextFrame, Rect)> = [(header, header_rect), (footer, footer_rect)]
        .into_iter()
        .filter_map(|(frame, rect)| Some((frame?, rect)))
        .collect();
    let count = pages.len();
    for (index, page) in pages.iter_mut().enumerate() {
        let numbers = PageNumbers {
            page: index + 1,
            count,
        };
        for &(frame, rect) in &boxes {
            let paragraphs = frame_paragraphs_on_page(doc, frame, encoding, Some(numbers));
            page.items
                .push(RenderItem::TextBlock(lay_out_block(rect, &paragraphs, measure)));
        }
    }
    crate::inline_object::lift_inline_objects(&mut pages, measure);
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
