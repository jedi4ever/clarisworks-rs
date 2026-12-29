//! Inline graphics: the graphics zone a `Graphic` token shows (`TextFrame.tokens`), drawn as
//! one [`InlineObject`] that sits in the text line at the token's position. Its size is the
//! union of the zone's object bounds (a picture's frame as placed, which may scale the
//! PICT); pictures, shapes and nested groups are drawn, text boxes inside are not yet.

use super::pictures::picture_item;
use super::shapes::{bounds_rect, shape_item};
use crate::inline_object::{InlineObject, InlineRef};
use crate::model::RenderItem;
use clarisworks::{Document, GraphicObject, ObjectKind, PlacedObject, Rect, TextFrame, TokenKind};
use std::collections::HashSet;
use std::sync::Arc;

/// How deep nested groups are followed (cycles in corrupt files end here too).
const MAX_DEPTH: usize = 8;

/// The inline object for graphics zone `zone_id`, when it has a size and draws something.
#[must_use]
pub fn inline_object(doc: &Document, zone_id: u16) -> Option<InlineRef> {
    let zone = doc.graphics.iter().find(|z| z.zone_id == zone_id)?;
    let extent = extent(&zone.objects)?;
    let mut items = Vec::new();
    draw_zone(doc, zone_id, (-extent.left, -extent.top), 0, &mut items);
    let (width, height) = (extent.width(), extent.height());
    (width > 0.0 && height > 0.0 && !items.is_empty())
        .then(|| Arc::new(InlineObject { width, height, items }))
}

/// The inline object of the `Graphic` token at byte `offset` of `frame`.
#[must_use]
pub fn inline_graphic(doc: &Document, frame: &TextFrame, offset: usize) -> Option<InlineRef> {
    frame
        .tokens
        .iter()
        .find(|t| t.position as usize == offset)
        .and_then(|token| match token.kind {
            TokenKind::Graphic { zone_id } => inline_object(doc, zone_id),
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
fn draw_zone(doc: &Document, zone_id: u16, offset: (f32, f32), depth: usize, items: &mut Vec<RenderItem>) {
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
                    items.push(picture_item(picture, bounds_rect(&placed)));
                }
            }
            ObjectKind::Group { zone_id: inner } => {
                let corner = (placed.bounds.left, placed.bounds.top);
                draw_zone(doc, inner, corner, depth + 1, items);
            }
            ObjectKind::TextFrame { .. } | ObjectKind::Zone { .. } => {}
            _ => items.extend(shape_item(doc, &placed)),
        }
    }
}
