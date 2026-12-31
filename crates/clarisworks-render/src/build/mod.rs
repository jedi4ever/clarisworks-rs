//! From a parsed [`Document`] to pages of placed items ([`RenderPage`]).
//!
//! Order of work: page geometry; the reading order ([`reading_order`]) flowed over pages
//! (paragraphs, media, notes); placed frames, tables, bitmaps (hooks); header and footer.

mod arrows;
mod aw6_table_items;
mod bitmaps;
mod chart;
mod db_clip;
mod db_field;
mod db_field_style;
mod db_items;
mod db_page_clip;
mod db_pages;
mod db_running;
mod db_value_text;
mod db_widgets;
mod drawing_running;
pub mod field_clock;
mod flow_blocks;
mod frame_breaks;
mod frame_items;
mod frames;
mod gradient_fill;
pub mod hooks;
mod inline_extent;
mod inline_objects;
mod line_flow;
mod linked_frames;
mod list_labels;
mod page_edges;
mod page_setup;
mod paint_frame;
mod paragraph_places;
mod paragraph_ranges;
mod picture_cache;
mod picture_text;
mod pictures;
mod reading_order;
mod ruler_format;
mod run_font;
mod run_style;
mod section_running;
mod sections;
mod shapes;
mod sheet_frame;
mod sheet_objects;
mod sheet_print_grid;
mod sheet_running;
mod stale_columns;
mod stored_lines;
mod table_borders;
mod table_cell_text;
mod table_cells;
mod table_fills;
pub mod table_grid;
mod table_headings;
mod table_item;
mod table_layout;
mod table_pages;
mod table_spill;
mod text_runs;
mod tokens;
mod trailing_pages;
mod wrap_objects;
mod wrap_outline;

pub use hooks::{PageGeometry, PageNumbers};
pub use page_setup::geometry_from_setup;
pub use paragraph_places::body_paragraph_places;
pub use pictures::{decode_pict, decode_picture, fitted_size, image_or_placeholder, picture_item};
pub use reading_order::{page_notes, reading_order, reading_order_for_pages, FlowBlock, FlowDoc, MediaBlock};
pub use ruler_format::{format_from_ruler, ruler_at};
pub use run_style::run_style;
pub use section_running::{running_by_page, running_rect, Running};
pub use text_runs::{frame_paragraphs, frame_paragraphs_for_layout, frame_paragraphs_on_page};

use crate::layout::{lay_out_block, PageCursor, PageNotes, TextMeasure};
use crate::model::{Rect, RenderItem, RenderPage};
use clarisworks::{Document, DocumentKind, Encoding};
use flow_blocks::flow_blocks;

/// An item and the page (0-based) it goes on.
#[derive(Debug, Clone, PartialEq)]
pub struct PlacedItem {
    /// The 0-based page the item goes on.
    pub page: usize,
    /// The item itself.
    pub item: RenderItem,
}

/// Lays the document out on pages, measuring text with `measure`; each picture is
/// decoded once however often it is placed.
#[must_use]
pub fn build_pages_with(doc: &Document, encoding: Encoding, measure: &dyn TextMeasure) -> Vec<RenderPage> {
    picture_cache::with_picture_cache(|| {
        stale_columns::with_current_columns(doc, encoding, measure, || lay_out_pages(doc, encoding, measure))
    })
}

fn lay_out_pages(doc: &Document, encoding: Encoding, measure: &dyn TextMeasure) -> Vec<RenderPage> {
    let geometry = hooks::page_geometry(doc);
    // A spreadsheet or database document's table comes first; text that flows (frames no
    // layout places yet) continues after it.
    // Placed frames and shapes go first: page-anchored graphics sit behind the body text
    // (a printed spreadsheet takes its objects onto its pages, after the cells).
    let mut placed = hooks::placed_items(doc, encoding, &geometry, measure);
    let tables = hooks::table_items(doc, encoding, &geometry, measure, &mut placed);
    let table_pages = tables.iter().map(|p| p.page + 1).max().unwrap_or(0);
    let mut cursor = PageCursor::new(geometry.content);
    cursor.set_obstacles(wrap_objects::body_obstacles(doc));
    // Footnotes go to the bottom of their mark's page (a body in frames places its own).
    let mut notes = PageNotes::new(page_notes(doc, encoding), geometry.content, measure);
    let blocks = reading_order_for_pages(doc, encoding).blocks;
    let mut flowed = flow_blocks(blocks, measure, &mut cursor, &mut notes);
    flowed.extend(notes_items(&notes, geometry.content));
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

    // A drawing prints every page of its grid, empty ones too, and nothing past it: text
    // that overflows its last frame is not printed (ADR 0041).
    let with_grid = doc.header.kind == DocumentKind::Drawing
        && doc.page.as_ref().is_some_and(|p| p.pages_across.is_some());
    let grid_pages = if with_grid { doc.layout().len() } else { 0 };
    let grid = doc.drawing_grid().filter(|_| with_grid);
    if let Some(grid) = grid {
        placed.retain(|p| p.page < grid_pages);
        flowed_pages = flowed_pages.min(grid_pages);
        // What crosses into the next page of the grid prints there too, cut at the edge.
        placed.extend(page_edges::edge_copies(&placed, geometry.content, grid));
    }
    let page_count = placed
        .iter()
        .map(|p| p.page + 1)
        .fold(flowed_pages.max(grid_pages).max(1), usize::max);
    let mut pages: Vec<RenderPage> = (0..page_count)
        .map(|_| RenderPage {
            size: geometry.paper,
            items: Vec::new(),
            // A drawing's grid cell and a slide print only what lies inside the content area.
            clip: (grid.is_some() || doc.presentation.is_some()).then_some(geometry.content),
        })
        .collect();
    for PlacedItem { page, item } in placed {
        pages[page].items.push(item);
    }
    if let Some(stored) = trailing_pages::stored_page_count(doc) {
        trailing_pages::drop_textless_pages_past(&mut pages, stored);
    }
    let (header_rect, footer_rect) = db_running::database_running_rects(doc, encoding, &geometry, measure)
        .unwrap_or_else(|| hooks::header_footer_rects(doc, &geometry));
    let count = pages.len();
    let running = running_by_page(doc, hooks::header_footer_frames(doc), count);
    for ((index, page), (header, footer)) in pages.iter_mut().enumerate().zip(running) {
        let numbers = PageNumbers {
            page: index + 1,
            count,
        };
        let boxes = [(header, header_rect, true), (footer, footer_rect, false)];
        for (frame, fallback, top) in boxes.into_iter().filter_map(|(f, r, t)| Some((f?, r, t))) {
            let rect = running_rect(doc, frame, top, geometry.content, fallback);
            let paragraphs = frame_paragraphs_on_page(doc, frame, encoding, Some(numbers));
            page.items
                .push(RenderItem::TextBlock(lay_out_block(rect, &paragraphs, measure)));
        }
    }
    crate::run_field::fill_page_fields(&mut pages, measure);
    crate::inline_object::lift_inline_objects(&mut pages, measure);
    pages
}

/// The footnotes of every page as placed items, at the bottom of `content`.
pub(crate) fn notes_items(notes: &PageNotes, content: Rect) -> Vec<PlacedItem> {
    notes
        .items(content)
        .into_iter()
        .map(|(page, item)| PlacedItem { page, item })
        .collect()
}
