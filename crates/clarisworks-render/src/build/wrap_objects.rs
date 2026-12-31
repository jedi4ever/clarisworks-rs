//! The page objects text wraps around (`GraphicStyle.wrap` Regular or Irregular), for the
//! body flow and for text boxes, as keep-out boxes: the object's bounds grown by its pen and,
//! sideways, its wrap gutter (ADR 0061); an irregular wrap of a shape keeps text out of its
//! outline instead (`wrap_outline`, ADR 0064).

use super::shapes::{bounds_rect, geometry};
use super::wrap_outline::outline_slices;
use crate::model::Rect;
use clarisworks::{Document, FramePosition, ObjectKind, PlacedObject, Wrap};

/// Every wrap object the layout places, with its 0-based page, that the body text flows
/// around: all of them but the body's own frames and header or footer frames.
#[must_use]
pub fn body_obstacles(doc: &Document) -> Vec<(usize, Rect)> {
    doc.layout()
        .iter()
        .flat_map(|page| {
            let index = usize::from(page.number.saturating_sub(1));
            page.objects
                .iter()
                .filter(|placed| wraps_text(doc, placed))
                .flat_map(keep_out)
                .map(move |rect| (index, rect))
                .collect::<Vec<_>>()
        })
        .collect()
}

/// The wrap objects among `in_front` (the objects drawn after a text box on its page).
#[must_use]
pub fn obstacles_in_front(doc: &Document, in_front: &[PlacedObject]) -> Vec<Rect> {
    in_front
        .iter()
        .filter(|placed| wraps_text(doc, placed))
        .flat_map(keep_out)
        .collect()
}

/// AppleWorks's wrap gutter for objects that store none (before ClarisWorks 5).
const DEFAULT_GUTTER: f32 = 5.0;

/// The boxes text keeps out of: for a regular wrap the object's bounds grown by its pen
/// width, and left and right by its gutter too (public "Press Release": a spreadsheet frame
/// at x 125-441 with a 2-point pen and a 5-point gutter; AppleWorks starts the text right of
/// it at 448 and stops it left of it before 118; public "Business Card 1": lines 3 points
/// below a label box are not pushed aside, so the gutter does not count above and below).
/// An irregular wrap of a shape other than a rectangle: its outline's slices.
fn keep_out(placed: &PlacedObject) -> Vec<Rect> {
    let style = &placed.object.style;
    let pen = if style.has_line() { style.line_width } else { 0.0 };
    let gutter = style.wrap_gutter.map_or(DEFAULT_GUTTER, f32::from);
    if matches!(style.wrap, Wrap::Irregular) {
        let outline = geometry(placed, true).and_then(|shape| outline_slices(&shape, pen, gutter));
        if let Some(slices) = outline {
            return slices;
        }
    }
    let bounds = bounds_rect(placed);
    vec![Rect {
        x: bounds.x - gutter - pen,
        y: bounds.y - pen,
        width: bounds.width + 2.0 * (gutter + pen),
        height: bounds.height + 2.0 * pen,
    }]
}

/// Whether text flows around `placed`: wrap is set and it is not a frame of the body,
/// a header or a footer.
fn wraps_text(doc: &Document, placed: &PlacedObject) -> bool {
    if !matches!(placed.object.style.wrap, Wrap::Regular | Wrap::Irregular) {
        return false;
    }
    match placed.object.kind {
        ObjectKind::TextFrame { zone_id, .. } => !doc.text_frames.iter().any(|frame| {
            frame.zone_id == zone_id
                && matches!(
                    frame.position,
                    FramePosition::Main | FramePosition::Header | FramePosition::Footer
                )
        }),
        _ => true,
    }
}
