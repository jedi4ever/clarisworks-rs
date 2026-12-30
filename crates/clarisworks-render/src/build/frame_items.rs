//! One placed object as a render item: a lone text box laid out in its frame (wrapping
//! around the wrap objects in front of it), a picture, a painting frame or a shape.

use super::frames::{flowing_frame, shown_text, Chain};
use super::shapes::{bounds_rect, object_rotation, shape_item};
use super::wrap_objects::obstacles_in_front;
use super::{frame_paragraphs_on_page, picture_item, PageNumbers};
use crate::layout::{lay_out_block_around, TextMeasure};
use crate::model::{ImageItem, Rect, RenderItem, RgbaImage};
use clarisworks::{Document, DocumentKind, Encoding, ObjectKind, PlacedObject, ZoneKind};
use std::collections::BTreeMap;

/// What drawing one placed object needs besides the object.
pub struct ItemContext<'a> {
    pub chains: &'a BTreeMap<u16, Chain>,
    pub encoding: Encoding,
    pub numbers: PageNumbers,
    pub measure: &'a dyn TextMeasure,
    /// The objects drawn after it on its page (text wraps around those).
    pub in_front: &'a [PlacedObject],
}

pub fn render_item(doc: &Document, placed: &PlacedObject, context: &ItemContext) -> Option<RenderItem> {
    let ItemContext {
        chains,
        encoding,
        numbers,
        measure,
        in_front,
    } = *context;
    let rect = bounds_rect(placed);
    match placed.object.kind {
        ObjectKind::TextFrame { zone_id, .. } => {
            let chain = chains.get(&zone_id)?;
            if flowing_frame(doc, zone_id, chain).is_some() {
                return None; // flowed through the chain afterwards
            }
            let frame = shown_text(doc, zone_id)?;
            let paragraphs = frame_paragraphs_on_page(doc, frame, encoding, Some(numbers));
            let obstacles = obstacles_in_front(doc, in_front);
            let mut block = lay_out_block_around(text_room(rect), &paragraphs, measure, &obstacles);
            block.rotation = object_rotation(placed);
            Some(RenderItem::TextBlock(block))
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
                    pdf: None,
                },
            }))
        }
        _ => shape_item(doc, placed),
    }
}

/// A frame's own rectangle (its fill and border, as stored in its record), drawn behind
/// the text box or zone it shows, in drawing documents; `None` for other objects and frames
/// that paint nothing. Other kinds keep frames unpainted: their body, header and database
/// frames store opaque white fills that AppleWorks does not print over the page (public
/// database layouts and a letterhead vanished under them).
pub fn frame_backdrop(doc: &Document, placed: &PlacedObject) -> Option<RenderItem> {
    if doc.header.kind != DocumentKind::Drawing
        || !matches!(
            placed.object.kind,
            ObjectKind::TextFrame { .. } | ObjectKind::Zone { .. }
        )
    {
        return None;
    }
    let mut rectangle = placed.clone();
    rectangle.object.kind = ObjectKind::Rectangle;
    shape_item(doc, &rectangle)
}

/// The box a lone text box's text is laid out in: the frame, a fifth taller (plus 4
/// points): our lines can still run longer than AppleWorks' (Liberation widths, a wrap
/// around an irregular outline taken as its box), and a block drops lines that do not fit
/// (DEAD-ENDS "Text boxes clipped to their stored height").
pub(super) fn text_room(frame: Rect) -> Rect {
    Rect {
        height: frame.height * 1.2 + 4.0,
        ..frame
    }
}
