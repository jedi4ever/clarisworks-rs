//! Placed items from `Document::layout()` (ADR 0014): every page's objects back to front
//! as shapes, text boxes (laid out inside their frame), pictures and painting bitmaps; then
//! the text of linked frame chains (`linked_frames`), on top. Backs hooks 7–9.

use super::arrows::arrow_items;
use super::chart::chart_items;
use super::frame_items::{frame_backdrop, render_item, ItemContext};
use super::linked_frames::{flow_through_frames_with_notes, pages_with_text};
use super::picture_text::picture_text_item;
use super::shapes::bounds_rect;
use super::shapes::print_grid::applies;
use super::sheet_frame::sheet_frame_items;
use super::{frame_paragraphs_for_layout, notes_items, page_notes, PageNumbers, PlacedItem};
use crate::layout::{PageNotes, TextMeasure};
use crate::model::Rect;
use clarisworks::{Document, DocumentKind, Encoding, FramePosition, ObjectKind, TextFrame};
use std::collections::{BTreeMap, HashSet};

/// Frames of one text zone: (link index, page, rectangle).
pub(super) type Chain = Vec<(u16, usize, Rect)>;

/// Every object the layout places, as render items with their 0-based page. A lone text
/// box is laid out in its frame (with page numbers); the body and linked chains flow
/// through their frames, overflow on new pages in `content`.
#[must_use]
pub fn layout_items(
    doc: &Document,
    encoding: Encoding,
    content: Rect,
    measure: &dyn TextMeasure,
) -> Vec<PlacedItem> {
    if super::db_items::printed_layout(doc).is_some() {
        return Vec::new(); // a database prints its layout's objects per part (`db_items`)
    }
    let pages = doc.layout();
    let count = pages.len();
    let chains = chains(doc);
    let mut items = Vec::new();
    for page in &pages {
        let index = usize::from(page.number.saturating_sub(1));
        let numbers = PageNumbers {
            page: index + 1,
            count,
        };
        for (index_on_page, placed) in page.objects.iter().enumerate() {
            let in_front = &page.objects[index_on_page + 1..];
            let item_context = ItemContext {
                chains: &chains,
                encoding,
                numbers,
                measure,
                in_front,
            };
            items.extend(frame_backdrop(doc, placed).map(|item| PlacedItem { page: index, item }));
            let text = picture_text_item(doc, placed, encoding, measure);
            for item in render_item(doc, placed, &item_context).into_iter().chain(text) {
                items.push(PlacedItem { page: index, item });
            }
            let cells = sheet_frame_items(doc, placed, encoding, measure).into_iter();
            let chart = chart_items(doc, placed, encoding, measure).into_iter();
            items.extend(cells.chain(chart).map(|item| PlacedItem { page: index, item }));
            let heads = arrow_items(placed, applies(doc)).into_iter();
            items.extend(heads.map(|item| PlacedItem { page: index, item }));
        }
    }
    for (zone_id, chain) in &chains {
        let Some(frame) = flowing_frame(doc, *zone_id, chain) else {
            continue;
        };
        items.extend(flow_chain(doc, frame, chain, encoding, content, measure));
    }
    items
}

/// The text of `frame` flowed through `chain`; the body's footnotes go to the bottom of
/// their mark's page.
fn flow_chain(
    doc: &Document,
    frame: &TextFrame,
    chain: &Chain,
    encoding: Encoding,
    content: Rect,
    measure: &dyn TextMeasure,
) -> Vec<PlacedItem> {
    let rects: Vec<(usize, Rect)> = chain.iter().map(|&(_, page, rect)| (page, rect)).collect();
    let paragraphs = frame_paragraphs_for_layout(doc, frame, encoding);
    if frame.position != FramePosition::Main {
        let obstacles = super::wrap_objects::chain_obstacles(doc, frame.zone_id);
        let mut items =
            flow_through_frames_with_notes(&paragraphs, &rects, content, measure, None, &obstacles);
        // A drawing prints only its canvas: what the chain cannot hold is not printed (ADR
        // 0041), nor in a spreadsheet's boxes (ADR 0075); word processing continues it on
        // new pages.
        if matches!(doc.header.kind, DocumentKind::Drawing | DocumentKind::Spreadsheet) {
            let last = rects.iter().map(|&(page, _)| page).max().unwrap_or(0);
            items.retain(|item| item.page <= last);
        }
        return items;
    }
    let mut notes = PageNotes::new(page_notes(doc, encoding), content, measure);
    let obstacles = super::wrap_objects::body_obstacles(doc);
    let mut items = flow_through_frames_with_notes(
        &paragraphs,
        &rects,
        content,
        measure,
        Some(&mut notes),
        &obstacles,
    );
    items.extend(notes_items(&notes, content));
    items
}

/// Pages (count from the first) that the body's text fills when it flows through its
/// frames; 0 when the body is not in frames or holds no text.
#[must_use]
pub fn body_chain_pages(
    doc: &Document,
    encoding: Encoding,
    content: Rect,
    measure: &dyn TextMeasure,
) -> usize {
    let Some(main) = doc.main_text_frame() else {
        return 0;
    };
    let Some(chain) = chains(doc).remove(&main.zone_id) else {
        return 0;
    };
    pages_with_text(&flow_chain(doc, main, &chain, encoding, content, measure))
}

/// Text zones the layout shows in frames (their text is not flowed again).
#[must_use]
pub fn placed_text_zones(doc: &Document) -> HashSet<u16> {
    chains(doc).into_keys().collect()
}

/// File offsets of the pictures the layout places.
#[must_use]
pub fn placed_picture_offsets(doc: &Document) -> HashSet<usize> {
    doc.layout()
        .iter()
        .flat_map(|page| &page.objects)
        .filter_map(|placed| match placed.object.kind {
            ObjectKind::Picture { data_offset } | ObjectKind::QuickTime { data_offset } => data_offset,
            _ => None,
        })
        .collect()
}

/// Frames per text zone, in link order then page order; headers, footers and footnotes
/// are drawn elsewhere and left out.
pub(super) fn chains(doc: &Document) -> BTreeMap<u16, Chain> {
    let mut chains: BTreeMap<u16, Chain> = BTreeMap::new();
    for page in doc.layout() {
        let index = usize::from(page.number.saturating_sub(1));
        for placed in &page.objects {
            if let ObjectKind::TextFrame { zone_id, link_index } = placed.object.kind {
                if shown_text(doc, zone_id).is_some() {
                    chains
                        .entry(zone_id)
                        .or_default()
                        .push((link_index, index, bounds_rect(placed)));
                }
            }
        }
    }
    for chain in chains.values_mut() {
        chain.sort_by_key(|&(link, page, _)| (link, page));
    }
    chains
}

/// The frame whose text flows through `chain`: the body, or a zone shown by several
/// linked frames (repeats of one frame on every page do not count).
pub(super) fn flowing_frame<'a>(doc: &'a Document, zone_id: u16, chain: &Chain) -> Option<&'a TextFrame> {
    let frame = shown_text(doc, zone_id)?;
    let linked = chain.iter().any(|&(link, _, _)| link != chain[0].0);
    (frame.position == FramePosition::Main || linked).then_some(frame)
}

/// The text frame a frame object shows, unless it is a header, footer or footnote.
pub(super) fn shown_text(doc: &Document, zone_id: u16) -> Option<&TextFrame> {
    doc.text_frames.iter().find(|frame| {
        frame.zone_id == zone_id
            && !matches!(
                frame.position,
                FramePosition::Header | FramePosition::Footer | FramePosition::Footnote
            )
    })
}
