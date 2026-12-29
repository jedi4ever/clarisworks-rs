//! Placed items from `Document::layout()` (ADR 0014): every page's objects back to front
//! as shapes, text boxes (laid out inside their frame), pictures and painting bitmaps; then
//! the text of linked frame chains (`linked_frames`), on top. Backs hooks 7–9.

use super::arrows::arrow_items;
use super::linked_frames::{flow_through_frames, pages_with_text};
use super::shapes::{bounds_rect, shape_item};
use super::{frame_paragraphs, frame_paragraphs_on_page, picture_item, PageNumbers, PlacedItem};
use crate::layout::{lay_out_block, TextMeasure};
use crate::model::{ImageItem, Rect, RenderItem, RgbaImage};
use clarisworks::{
    Document, DocumentKind, Encoding, FramePosition, ObjectKind, PlacedObject, TextFrame, ZoneKind,
};
use std::collections::{BTreeMap, HashSet};

/// Frames of one text zone: (link index, page, rectangle).
type Chain = Vec<(u16, usize, Rect)>;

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
        for placed in &page.objects {
            if let Some(item) = render_item(doc, placed, &chains, encoding, numbers, measure) {
                items.push(PlacedItem { page: index, item });
            }
            let heads = arrow_items(placed).into_iter();
            items.extend(heads.map(|item| PlacedItem { page: index, item }));
        }
    }
    for (zone_id, chain) in &chains {
        let Some(frame) = flowing_frame(doc, *zone_id, chain) else {
            continue;
        };
        let rects: Vec<(usize, Rect)> = chain.iter().map(|&(_, page, rect)| (page, rect)).collect();
        let paragraphs = frame_paragraphs(doc, frame, encoding);
        items.extend(flow_through_frames(&paragraphs, &rects, content, measure));
    }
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
    let rects: Vec<(usize, Rect)> = chain.iter().map(|&(_, page, rect)| (page, rect)).collect();
    let paragraphs = frame_paragraphs(doc, main, encoding);
    pages_with_text(&flow_through_frames(&paragraphs, &rects, content, measure))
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
fn chains(doc: &Document) -> BTreeMap<u16, Chain> {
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
fn flowing_frame<'a>(doc: &'a Document, zone_id: u16, chain: &Chain) -> Option<&'a TextFrame> {
    let frame = shown_text(doc, zone_id)?;
    let linked = chain.iter().any(|&(link, _, _)| link != chain[0].0);
    (frame.position == FramePosition::Main || linked).then_some(frame)
}

fn render_item(
    doc: &Document,
    placed: &PlacedObject,
    chains: &BTreeMap<u16, Chain>,
    encoding: Encoding,
    numbers: PageNumbers,
    measure: &dyn TextMeasure,
) -> Option<RenderItem> {
    let rect = bounds_rect(placed);
    match placed.object.kind {
        ObjectKind::TextFrame { zone_id, .. } => {
            let chain = chains.get(&zone_id)?;
            if flowing_frame(doc, zone_id, chain).is_some() {
                return None; // flowed through the chain afterwards
            }
            let frame = shown_text(doc, zone_id)?;
            let paragraphs = frame_paragraphs_on_page(doc, frame, encoding, Some(numbers));
            Some(RenderItem::TextBlock(lay_out_block(
                text_room(rect),
                &paragraphs,
                measure,
            )))
        }
        ObjectKind::Picture { data_offset } | ObjectKind::QuickTime { data_offset } => {
            let picture = doc.pictures.iter().find(|p| Some(p.offset) == data_offset)?;
            Some(picture_item(picture, rect))
        }
        ObjectKind::Zone {
            zone_id,
            kind: ZoneKind::Painting,
            ..
        } if doc.header.kind != DocumentKind::Painting => {
            let bitmap = doc.bitmaps.iter().find(|b| b.zone_id == zone_id)?;
            Some(RenderItem::Image(ImageItem {
                rect,
                image: RgbaImage {
                    width: bitmap.width,
                    height: bitmap.height,
                    pixels: bitmap.to_rgba(),
                    jpeg: None,
                },
            }))
        }
        _ => shape_item(doc, placed),
    }
}

/// The box a lone text box's text is laid out in: the frame, a fifth taller (plus 4
/// points): Liberation lines run taller than the Mac fonts the frames were sized for
/// (DEAD-ENDS "Text boxes clipped to their stored height").
pub(super) fn text_room(frame: Rect) -> Rect {
    Rect {
        height: frame.height * 1.2 + 4.0,
        ..frame
    }
}

/// The text frame a frame object shows, unless it is a header, footer or footnote.
fn shown_text(doc: &Document, zone_id: u16) -> Option<&TextFrame> {
    doc.text_frames.iter().find(|frame| {
        frame.zone_id == zone_id
            && !matches!(
                frame.position,
                FramePosition::Header | FramePosition::Footer | FramePosition::Footnote
            )
    })
}
