//! Placed items from `Document::layout()` (ADR 0014): every page's objects back to front
//! as shapes, text boxes (laid out inside their frame), pictures and painting bitmaps.
//! Backs the frame hooks 7–9 in [`super::hooks`].

use super::shapes::{bounds_rect, shape_item};
use super::{frame_paragraphs_on_page, picture_item, PageNumbers, PlacedItem};
use crate::layout::{lay_out_block, TextMeasure};
use crate::model::{ImageItem, RenderItem, RgbaImage};
use clarisworks::{
    Document, DocumentKind, Encoding, FramePosition, ObjectKind, PlacedObject, TextFrame, ZoneKind,
};
use std::collections::HashSet;

/// Every object the layout places, as render items with their 0-based page; text boxes
/// show page-number fields for their page.
#[must_use]
pub fn layout_items(doc: &Document, encoding: Encoding, measure: &dyn TextMeasure) -> Vec<PlacedItem> {
    let pages = doc.layout();
    let count = pages.len();
    let mut items = Vec::new();
    for page in &pages {
        let index = usize::from(page.number.saturating_sub(1));
        let numbers = PageNumbers {
            page: index + 1,
            count,
        };
        for placed in &page.objects {
            if let Some(item) = render_item(doc, placed, encoding, numbers, measure) {
                items.push(PlacedItem { page: index, item });
            }
        }
    }
    items
}

/// Text zones the layout shows in a frame of their own.
#[must_use]
pub fn placed_text_zones(doc: &Document) -> HashSet<u16> {
    doc.layout()
        .iter()
        .flat_map(|page| &page.objects)
        .filter_map(|placed| placed_text_frame(doc, placed).map(|frame| frame.zone_id))
        .collect()
}

/// File offsets of the pictures the layout places.
#[must_use]
pub fn placed_picture_offsets(doc: &Document) -> HashSet<usize> {
    doc.layout()
        .iter()
        .flat_map(|page| &page.objects)
        .filter_map(|placed| match placed.object.kind {
            ObjectKind::Picture { data_offset } => data_offset,
            _ => None,
        })
        .collect()
}

fn render_item(
    doc: &Document,
    placed: &PlacedObject,
    encoding: Encoding,
    numbers: PageNumbers,
    measure: &dyn TextMeasure,
) -> Option<RenderItem> {
    let rect = bounds_rect(placed);
    match placed.object.kind {
        ObjectKind::TextFrame { .. } => {
            let frame = placed_text_frame(doc, placed)?;
            let paragraphs = frame_paragraphs_on_page(doc, frame, encoding, Some(numbers));
            Some(RenderItem::TextBlock(lay_out_block(
                text_room(rect),
                &paragraphs,
                measure,
            )))
        }
        ObjectKind::Picture { data_offset } => {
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
                },
            }))
        }
        _ => shape_item(placed),
    }
}

/// The box text is laid out in: the frame, a fifth taller (plus 4 points). The bundled
/// Liberation fonts have taller lines than the Mac fonts the frames were sized for, and a
/// block drops every line that does not fit, so a one-line title in a tight frame vanished
/// (corpus: "Certificate 4", "Annual Report").
fn text_room(frame: crate::model::Rect) -> crate::model::Rect {
    crate::model::Rect {
        height: frame.height * 1.2 + 4.0,
        ..frame
    }
}

/// The text frame a placed object shows in a box of its own: the first frame of a
/// linked chain, and not the body, a header, footer or footnote (drawn elsewhere).
fn placed_text_frame<'a>(doc: &'a Document, placed: &PlacedObject) -> Option<&'a TextFrame> {
    let ObjectKind::TextFrame {
        zone_id,
        link_index: 0,
    } = placed.object.kind
    else {
        return None;
    };
    doc.text_frames.iter().find(|frame| {
        frame.zone_id == zone_id
            && !matches!(
                frame.position,
                FramePosition::Main | FramePosition::Header | FramePosition::Footer | FramePosition::Footnote
            )
    })
}
