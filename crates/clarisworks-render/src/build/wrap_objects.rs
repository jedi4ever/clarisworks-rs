//! The page objects text wraps around (`GraphicStyle.wrap` Regular or Irregular), for the
//! body flow and for text boxes, as keep-out boxes: the object's bounds grown by its pen and,
//! sideways, its wrap gutter (ADR 0061); an irregular wrap of a shape keeps text out of its
//! outline instead (`wrap_outline`, ADR 0064). A text frame wraps round the wrap objects in
//! front of it, alone or linked, when its text zone is linkable (ADR 0067, ADR 0069).

use super::shapes::{bounds_rect, geometry};
use super::wrap_outline::outline_slices;
use crate::model::Rect;
use clarisworks::{Document, FramePosition, Generation, ObjectKind, PlacedObject, Wrap};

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
                .flat_map(|placed| keep_out(placed, turns(doc)))
                .map(move |rect| (index, rect))
                .collect::<Vec<_>>()
        })
        .collect()
}

/// The wrap objects among `in_front` (the objects drawn after the text box showing zone
/// `zone_id` on its page).
#[must_use]
pub fn obstacles_in_front(doc: &Document, zone_id: u16, in_front: &[PlacedObject]) -> Vec<Rect> {
    if !frame_wraps(doc, zone_id) {
        return Vec::new();
    }
    in_front
        .iter()
        .filter(|placed| wraps_text(doc, placed))
        .flat_map(|placed| keep_out(placed, turns(doc)))
        .collect()
}

/// The wrap objects in front of the frames of text zone `zone_id` (a linked chain), with
/// their 0-based page: public ClarisWorks 5 drawings `Annual Report` (two columns round a
/// chart) and `Newsletter 3` (a column moved below a rectangle) print so in AppleWorks 6.
#[must_use]
pub fn chain_obstacles(doc: &Document, zone_id: u16) -> Vec<(usize, Rect)> {
    let mut obstacles = Vec::new();
    if !frame_wraps(doc, zone_id) {
        return obstacles;
    }
    for page in doc.layout() {
        let index = usize::from(page.number.saturating_sub(1));
        for (at, placed) in page.objects.iter().enumerate() {
            if matches!(placed.object.kind, ObjectKind::TextFrame { zone_id: z, .. } if z == zone_id) {
                let in_front = page.objects[at + 1..]
                    .iter()
                    .filter(|other| other.object.linked_zone() != Some(zone_id))
                    .filter(|other| wraps_text(doc, other));
                let rects = in_front.flat_map(|other| keep_out(other, turns(doc)));
                obstacles.extend(rects.map(|rect| (index, rect)));
            }
        }
    }
    obstacles
}

/// Whether the frames of text zone `zone_id` wrap round the wrap objects in front of them:
/// when the zone is linkable (made with Options > Frame Links on, ADR 0069), in every kind of
/// document. Measured in AppleWorks 6: public ClarisWorks 5 drawings wrap their linkable chains
/// and lone frames (`Annual Report`, `Newsletter 1`, `Newsletter 3`), not their plain frames
/// beside them (rectangles a script added over `Annual Report` zone 6 and `Newsletter 1` zone
/// 15); drawings without linkable frames (`Holiday Letter`, `Business Plan`, `Direct Mail`,
/// the drawings of `drawing_wrap_specs.py`) and plain word-processing text boxes (`wb_*`)
/// print their lines under the object.
fn frame_wraps(doc: &Document, zone_id: u16) -> bool {
    doc.text_frames
        .iter()
        .any(|frame| frame.zone_id == zone_id && frame.linkable)
}

/// AppleWorks's wrap gutter for objects that store none (before ClarisWorks 5).
const DEFAULT_GUTTER: f32 = 5.0;

/// The boxes text keeps out of: for a regular wrap the object's bounds grown by its pen
/// width, and left and right by its gutter too (public "Press Release": a spreadsheet frame
/// at x 125-441 with a 2-point pen and a 5-point gutter; AppleWorks starts the text right of
/// it at 448 and stops it left of it before 118; public "Business Card 1": lines 3 points
/// below a label box are not pushed aside, so the gutter does not count above and below).
/// A line keeps half its pen sideways and the whole pen above and below
/// (`drawing_wrap_specs.py` `ln_*_regular`, ADR 0067). An
/// irregular wrap of a shape other than a rectangle: its outline's slices.
fn keep_out(placed: &PlacedObject, turned: bool) -> Vec<Rect> {
    let style = &placed.object.style;
    let mut pen = if style.has_line() { style.line_width } else { 0.0 };
    let gutter = style.wrap_gutter.map_or(DEFAULT_GUTTER, f32::from);
    if matches!(style.wrap, Wrap::Irregular) {
        let outline = geometry(placed, true, false).and_then(|shape| outline_slices(&shape, pen, gutter));
        if let Some(slices) = outline {
            return slices;
        }
    }
    // A line keeps half its pen sideways, the whole pen above and below; a turned box keeps
    // the gutter above and below too.
    let mut above = pen;
    if matches!(placed.object.kind, ObjectKind::Line { .. }) {
        pen /= 2.0;
    }
    let mut bounds = bounds_rect(placed);
    if turned && placed.object.rotation % 360 != 0 {
        bounds = turned_box(bounds, f32::from(placed.object.rotation));
        above += gutter;
    }
    vec![Rect {
        x: bounds.x - gutter - pen,
        y: bounds.y - above,
        width: bounds.width + 2.0 * (gutter + pen),
        height: bounds.height + 2.0 * above,
    }]
}

/// Whether a rotated object's regular wrap keeps text out of its turned box: in files saved
/// before AppleWorks 6, grown by the pen and the gutter all round (public ClarisWorks 5
/// `Newsletter 1`: a column skips the lines from 11 points above a text frame turned 16
/// degrees to 11 points below its lowest corner, pen 6 and gutter 5), while AppleWorks 6
/// documents whose objects a script turned wrap round the unturned box (ADR 0064).
fn turns(doc: &Document) -> bool {
    doc.header.generation != Generation::AppleWorks6
}

/// The bounding box of `rect` turned by `degrees` about its centre.
fn turned_box(rect: Rect, degrees: f32) -> Rect {
    let (sin, cos) = degrees.to_radians().sin_cos();
    let width = rect.width * cos.abs() + rect.height * sin.abs();
    let height = rect.width * sin.abs() + rect.height * cos.abs();
    Rect {
        x: rect.x + (rect.width - width) / 2.0,
        y: rect.y + (rect.height - height) / 2.0,
        width,
        height,
    }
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

#[cfg(test)]
#[path = "wrap_objects_test.rs"]
mod tests;
