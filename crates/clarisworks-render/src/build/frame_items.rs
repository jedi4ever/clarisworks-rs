//! One placed object as a render item: a lone text box laid out in its frame (wrapping
//! around the wrap objects in front of it), a picture, a painting frame or a shape.

use super::frames::{flowing_frame, shown_text, Chain};
use super::picture_text::{pixels_without_text, placed_picture_text};
use super::shapes::print_grid::{applies, printed_rect};
use super::shapes::{bounds_rect, object_rotation, printed_shape_item, shape_item};
use super::stored_lines::room_for_stored_lines;
use super::wrap_objects::obstacles_in_front;
use super::{frame_paragraphs_on_page, image_or_placeholder, picture_item, PageNumbers};
use crate::layout::{lay_out_block_around, TextMeasure};
use crate::model::{Rect, RenderItem};
use clarisworks::{Document, DocumentKind, Encoding, FramePosition, ObjectKind, PlacedObject, ZoneKind};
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
    let printed = applies(doc);
    let rect = if printed {
        printed_rect(placed)
    } else {
        bounds_rect(placed)
    };
    match placed.object.kind {
        ObjectKind::TextFrame { zone_id, .. } => {
            let chain = chains.get(&zone_id)?;
            if flowing_frame(doc, zone_id, chain).is_some() {
                return None; // flowed through the chain afterwards
            }
            let frame = shown_text(doc, zone_id)?;
            let paragraphs = frame_paragraphs_on_page(doc, frame, encoding, Some(numbers));
            let obstacles = obstacles_in_front(doc, zone_id, in_front);
            // Text keeps its stored bounds: frame text is laid out by `layout` (ADR 0077 left
            // it on fractional points; whole points moved public newsletter columns).
            let mut room = text_room(bounds_rect(placed));
            if obstacles.is_empty() {
                room = room_for_stored_lines(&frame.stored_columns, &paragraphs, room, measure);
            }
            let mut block = lay_out_block_around(room, &paragraphs, measure, &obstacles);
            block.rotation = object_rotation(placed);
            Some(RenderItem::TextBlock(block))
        }
        ObjectKind::Picture { data_offset } | ObjectKind::QuickTime { data_offset } => {
            let picture = doc.pictures.iter().find(|p| Some(p.offset) == data_offset)?;
            let item = match placed_picture_text(doc, placed) {
                Some((_, text)) => image_or_placeholder(pixels_without_text(&text), rect),
                None => picture_item(picture, rect),
            };
            Some(turned(item, placed))
        }
        ObjectKind::Zone {
            zone_id,
            kind: ZoneKind::Painting,
            ..
        } if doc.header.kind != DocumentKind::Painting => {
            super::paint_frame::paint_frame_item(doc, zone_id, rect)
        }
        _ if printed => printed_shape_item(doc, placed),
        _ => shape_item(doc, placed),
    }
}

/// A picture item turned by its object's rotation word and mirrored when the object says so
/// (a placeholder outline turns too).
fn turned(mut item: RenderItem, placed: &PlacedObject) -> RenderItem {
    let rotation = object_rotation(placed);
    match &mut item {
        RenderItem::Image(image) => {
            image.rotation = rotation;
            image.mirrored = placed.object.is_mirrored();
        }
        RenderItem::Shape(shape) => shape.rotation = rotation,
        _ => {}
    }
    item
}

/// A frame's own rectangle (its fill and border, as stored in its record), drawn behind
/// the text box or zone it shows, in drawing documents; `None` for other objects and frames
/// that paint nothing. Other kinds keep frames unpainted: their body, header and database
/// frames store opaque white fills that AppleWorks does not print over the page (public
/// database layouts and a letterhead vanished under them). Spreadsheet frames are the
/// exception: AppleWorks paints their fill in every kind (public `Memo 1`: a white frame over
/// its black shadow), and their border after the cells (`sheet_frame`), so only the fill here.
/// A spreadsheet document's text boxes print their border, and their fill only when it is
/// solid white and the box has a border (public `Gradebook`'s instruction boxes cover the
/// grid; `Event Budget`'s yellow note box prints its border only; ADR 0075). Word-processing
/// free-standing text boxes print both (synthetic `ds_box_wp`, ADR 0077).
pub fn frame_backdrop(doc: &Document, placed: &PlacedObject) -> Option<RenderItem> {
    if shows_sheet(doc, placed) {
        return frame_rectangle(doc, placed, FramePaint::Fill);
    }
    let text_box = matches!(placed.object.kind, ObjectKind::TextFrame { .. });
    if doc.header.kind == DocumentKind::Spreadsheet && text_box {
        let style = &placed.object.style;
        let white = style.fill_pattern == SOLID
            && style
                .fill_color
                .is_some_and(|c| (c.r, c.g, c.b) == (255, 255, 255));
        let paint = if white && style.line_width > 0.0 {
            FramePaint::Both
        } else {
            FramePaint::Border
        };
        return frame_rectangle(doc, placed, paint);
    }
    if doc.header.kind == DocumentKind::WordProcessing && free_text_box(doc, placed) {
        return frame_rectangle(doc, placed, FramePaint::Both);
    }
    if doc.header.kind != DocumentKind::Drawing
        || !matches!(
            placed.object.kind,
            ObjectKind::TextFrame { .. } | ObjectKind::Zone { .. }
        )
    {
        return None;
    }
    frame_rectangle(doc, placed, FramePaint::Both)
}

/// The solid fill pattern (pattern 1 is none).
const SOLID: u8 = 2;

/// Whether `placed` shows a free-standing text box (not a body, header, footer or footnote).
fn free_text_box(doc: &Document, placed: &PlacedObject) -> bool {
    let ObjectKind::TextFrame { zone_id, .. } = placed.object.kind else {
        return false;
    };
    doc.text_frames
        .iter()
        .any(|frame| frame.zone_id == zone_id && frame.position == FramePosition::Frame)
}

/// Which part of a frame's rectangle to draw.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FramePaint {
    Fill,
    Border,
    Both,
}

/// The frame's stored fill and border as a rectangle, or the part `paint` asks for.
pub fn frame_rectangle(doc: &Document, placed: &PlacedObject, paint: FramePaint) -> Option<RenderItem> {
    let mut rectangle = placed.clone();
    rectangle.object.kind = ObjectKind::Rectangle;
    let item = if applies(doc) {
        printed_shape_item(doc, &rectangle)
    } else {
        shape_item(doc, &rectangle)
    };
    let RenderItem::Shape(mut shape) = item? else {
        return None;
    };
    match paint {
        FramePaint::Fill => (shape.stroke, shape.stroke_pattern) = (None, None),
        FramePaint::Border => (shape.fill, shape.fill_pattern, shape.gradient) = (None, None, None),
        FramePaint::Both => {}
    }
    (shape.fill.is_some() || shape.stroke.is_some() || shape.gradient.is_some())
        .then_some(RenderItem::Shape(shape))
}

/// Whether `placed` is a frame showing a spreadsheet other than the document's own.
pub fn shows_sheet(doc: &Document, placed: &PlacedObject) -> bool {
    match placed.object.kind {
        ObjectKind::Zone {
            zone_id,
            kind: ZoneKind::Spreadsheet,
            ..
        } => !(zone_id == 1 && doc.header.kind == DocumentKind::Spreadsheet),
        _ => false,
    }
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
