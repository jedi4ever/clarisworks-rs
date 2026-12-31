//! Arrow heads on lines (`GraphicStyle::arrows`: zone-type bits 0x40 start, 0x80 end): a
//! filled triangle in the line colour with its tip on the line's end. The file stores no
//! head size; the triangle grows with the pen: [`HEAD_LENGTH`] + 3 × width long, half as
//! wide (chosen to look like the application's heads on the private set's charts).

use super::shapes::pdf_rgb;
use super::shapes::print_grid::{pen_shift, placed_point};
use crate::model::{RenderItem, ShapeGeometry, ShapeItem};
use clarisworks::{ObjectKind, PlacedObject, Point};

/// Head length of a hairline, in points.
const HEAD_LENGTH: f32 = 5.0;

/// The heads of a placed line or open polygon; empty without arrows or a drawn line. On
/// whole points with the pen half a point up and left when `printed` (ADR 0077).
#[must_use]
pub fn arrow_items(placed: &PlacedObject, printed: bool) -> Vec<RenderItem> {
    let style = &placed.object.style;
    let (at_start, at_end) = style.arrows;
    if !(at_start || at_end) || !style.has_line() {
        return Vec::new();
    }
    let Some(color) = style.line_paint().map(pdf_rgb) else {
        return Vec::new();
    };
    // On the line as printed: whole points, an odd pen half a point up and left (ADR 0077).
    let shift = if printed { pen_shift(style.line_width) } else { 0.0 };
    let moved = |p: Point| {
        let (x, y) = placed_point(placed, p, printed);
        (x - shift, y - shift)
    };
    let (first, last) = match &placed.object.kind {
        ObjectKind::Line { start, end } => ((moved(*end), moved(*start)), (moved(*start), moved(*end))),
        ObjectKind::Polygon {
            points,
            closed: false,
            ..
        } if points.len() >= 2 => {
            let n = points.len();
            (
                (moved(points[1].at), moved(points[0].at)),
                (moved(points[n - 2].at), moved(points[n - 1].at)),
            )
        }
        _ => return Vec::new(),
    };
    let width = style.line_width;
    let mut heads = Vec::new();
    for (wanted, (from, tip)) in [(at_start, first), (at_end, last)] {
        if let Some(points) = wanted.then(|| head(from, tip, width)).flatten() {
            heads.push(RenderItem::Shape(ShapeItem {
                geometry: ShapeGeometry::Polyline { points, closed: true },
                fill: Some(color),
                stroke: None,
                stroke_width: 0.0,
                gradient: None,
                fill_pattern: None,
                stroke_pattern: None,
                rotation: super::shapes::object_rotation(placed),
            }));
        }
    }
    heads
}

/// The triangle at `tip` for a line arriving from `from`; `None` for a zero-length line.
fn head(from: (f32, f32), tip: (f32, f32), width: f32) -> Option<Vec<(f32, f32)>> {
    let (dx, dy) = (tip.0 - from.0, tip.1 - from.1);
    let length = dx.hypot(dy);
    if length < f32::EPSILON {
        return None;
    }
    let (ux, uy) = (dx / length, dy / length);
    let head = HEAD_LENGTH + 3.0 * width;
    let half = head / 2.0 / 2.0 + width / 2.0;
    let base = (tip.0 - ux * head, tip.1 - uy * head);
    Some(vec![
        tip,
        (base.0 - uy * half, base.1 + ux * half),
        (base.0 + uy * half, base.1 - ux * half),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_head_points_along_the_line_with_its_tip_on_the_end() {
        let points = head((0.0, 0.0), (100.0, 0.0), 1.0).unwrap();
        assert_eq!(points[0], (100.0, 0.0));
        assert!((points[1].0 - 92.0).abs() < 1e-4 && (points[2].0 - 92.0).abs() < 1e-4);
        assert!(
            (points[1].1 + points[2].1).abs() < 1e-4,
            "symmetric about the line"
        );
        assert!((points[1].1 - points[2].1).abs() > 3.0, "has a width");
    }

    #[test]
    fn a_zero_length_line_has_no_head() {
        assert!(head((5.0, 5.0), (5.0, 5.0), 1.0).is_none());
    }
}
