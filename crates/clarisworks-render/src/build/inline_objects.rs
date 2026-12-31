//! Inline graphics: the graphics zone a `Graphic` token shows (`TextFrame.tokens`), drawn as
//! one [`InlineObject`] that sits in the text line at the token's position. Its size is the
//! union of the zone's object bounds (a picture's frame as placed, which may scale the
//! PICT); pictures, paint frames, shapes, nested groups, text boxes and AppleWorks 6 tables
//! are drawn (text boxes are laid out when the object is lifted onto its page).

use super::arrows::arrow_items;
use super::aw6_table_items::{table_items, table_text_boxes};
use super::frame_items::text_room;
use super::pictures::picture_item;
use super::shapes::{bounds_rect, shape_item};
use super::text_runs::frame_paragraphs;
use crate::inline_object::{InlineObject, InlineRef, InlineTextBox};
use crate::model::RenderItem;
use clarisworks::{
    Document, Encoding, GraphicObject, ObjectKind, PlacedObject, Rect, TextFrame, TokenKind, ZoneKind,
};
use std::cell::Cell;
use std::collections::HashSet;
use std::sync::Arc;

thread_local! {
    /// Inline objects being built on this thread (a text box's text may hold another one).
    static NESTING: Cell<usize> = const { Cell::new(0) };
}

/// What one zone draws: items and text boxes, relative to the object's corner.
#[derive(Default)]
struct Drawn {
    items: Vec<RenderItem>,
    text_boxes: Vec<InlineTextBox>,
}

/// How deep nested groups are followed (cycles in corrupt files end here too).
const MAX_DEPTH: usize = 8;

/// The inline object for graphics zone `zone_id`, when it has a size and draws something.
#[must_use]
pub fn inline_object(doc: &Document, zone_id: u16, encoding: Encoding) -> Option<InlineRef> {
    let zone = doc.graphics.iter().find(|z| z.zone_id == zone_id)?;
    let extent = extent(&zone.objects)?;
    let nesting = NESTING.with(Cell::get);
    if nesting >= MAX_DEPTH {
        return None;
    }
    NESTING.with(|n| n.set(nesting + 1));
    let mut drawn = Drawn::default();
    draw_zone(doc, zone_id, (-extent.left, -extent.top), 0, encoding, &mut drawn);
    NESTING.with(|n| n.set(nesting));
    let (width, height) = (extent.width(), extent.height());
    let anything = !drawn.items.is_empty() || !drawn.text_boxes.is_empty();
    (width > 0.0 && height > 0.0 && anything).then(|| {
        Arc::new(InlineObject {
            width,
            height,
            items: drawn.items,
            text_boxes: drawn.text_boxes,
        })
    })
}

/// The inline object of the `Graphic` token at byte `offset` of `frame`.
#[must_use]
pub fn inline_graphic(
    doc: &Document,
    frame: &TextFrame,
    offset: usize,
    encoding: Encoding,
) -> Option<InlineRef> {
    frame
        .tokens
        .iter()
        .find(|t| t.position as usize == offset)
        .and_then(|token| match token.kind {
            TokenKind::Graphic { zone_id } => inline_object(doc, zone_id, encoding),
            _ => None,
        })
}

/// File offsets of the pictures that inline objects draw (they do not flow after the body).
#[must_use]
pub fn inline_picture_offsets(doc: &Document) -> HashSet<usize> {
    let mut offsets = HashSet::new();
    let zones = doc
        .text_frames
        .iter()
        .flat_map(|frame| &frame.tokens)
        .filter_map(|t| match t.kind {
            TokenKind::Graphic { zone_id } => Some(zone_id),
            _ => None,
        });
    for zone_id in zones {
        let zone = doc.graphics.iter().find(|z| z.zone_id == zone_id);
        if zone.and_then(|z| extent(&z.objects)).is_some() {
            collect_pictures(doc, zone_id, 0, &mut offsets);
        }
    }
    offsets
}

fn collect_pictures(doc: &Document, zone_id: u16, depth: usize, offsets: &mut HashSet<usize>) {
    let Some(zone) = doc.graphics.iter().find(|z| z.zone_id == zone_id) else {
        return;
    };
    for object in &zone.objects {
        match object.kind {
            ObjectKind::Picture { data_offset } | ObjectKind::QuickTime { data_offset } => {
                offsets.extend(data_offset);
            }
            ObjectKind::Group { zone_id: inner } if depth < MAX_DEPTH => {
                collect_pictures(doc, inner, depth + 1, offsets);
            }
            _ => {}
        }
    }
}

/// The union of the objects' bounds.
fn extent(objects: &[GraphicObject]) -> Option<Rect> {
    objects.iter().map(|o| o.bounds).reduce(|a, b| Rect {
        left: a.left.min(b.left),
        top: a.top.min(b.top),
        right: a.right.max(b.right),
        bottom: a.bottom.max(b.bottom),
    })
}

/// Draws zone `zone_id`'s objects moved by `offset`, back to front.
fn draw_zone(
    doc: &Document,
    zone_id: u16,
    offset: (f32, f32),
    depth: usize,
    encoding: Encoding,
    drawn: &mut Drawn,
) {
    if depth > MAX_DEPTH {
        return;
    }
    let Some(zone) = doc.graphics.iter().find(|z| z.zone_id == zone_id) else {
        return;
    };
    let mut objects: Vec<&GraphicObject> = zone.objects.iter().collect();
    objects.sort_by_key(|o| o.z_order);
    for object in objects {
        let placed = PlacedObject {
            bounds: object.bounds.translated(offset.0, offset.1),
            offset,
            zone_id,
            object: object.clone(),
        };
        match object.kind {
            ObjectKind::Picture { data_offset } | ObjectKind::QuickTime { data_offset } => {
                if let Some(picture) = doc.pictures.iter().find(|p| Some(p.offset) == data_offset) {
                    drawn.items.push(picture_item(picture, bounds_rect(&placed)));
                }
            }
            ObjectKind::Group { zone_id: inner } => {
                let corner = (placed.bounds.left, placed.bounds.top);
                draw_zone(doc, inner, corner, depth + 1, encoding, drawn);
            }
            ObjectKind::TextFrame { zone_id: text, .. } => {
                if let Some(frame) = doc.text_frames.iter().find(|f| f.zone_id == text) {
                    drawn.text_boxes.push(InlineTextBox {
                        rect: text_room(bounds_rect(&placed)),
                        paragraphs: frame_paragraphs(doc, frame, encoding),
                    });
                }
            }
            ObjectKind::Zone {
                zone_id: table,
                kind: ZoneKind::Table,
                ..
            } => {
                if let Some(table) = doc.aw6_tables.iter().find(|t| t.zone_id == table) {
                    let corner = (placed.bounds.left, placed.bounds.top);
                    drawn.items.extend(table_items(doc, table, corner));
                    drawn
                        .text_boxes
                        .extend(table_text_boxes(doc, table, corner, encoding));
                }
            }
            ObjectKind::Zone {
                zone_id: paint,
                kind: ZoneKind::Painting,
                ..
            } => drawn
                .items
                .extend(super::bitmaps::paint_frame_item(doc, paint, bounds_rect(&placed))),
            ObjectKind::Zone { .. } => {}
            _ => {
                drawn.items.extend(shape_item(doc, &placed));
                drawn.items.extend(arrow_items(&placed));
            }
        }
    }
}
