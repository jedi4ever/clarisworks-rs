//! Type-specific bytes of shape records (libmwaw `ClarisWksGraph::readShape`).

use crate::byte_reader::ByteReader;
use crate::graphics::geometry::{Point, Rect};
use crate::graphics::object::ObjectKind;

/// A line runs between the stored corners; zone-type bit 0 swaps the
/// vertical ends (bottom-left to top-right).
#[must_use]
pub fn line(corners: [Point; 2], swap_vertical: bool) -> ObjectKind {
    let (first_y, second_y) = if swap_vertical {
        (corners[1].y, corners[0].y)
    } else {
        (corners[0].y, corners[1].y)
    };
    ObjectKind::Line {
        start: Point {
            x: corners[0].x,
            y: first_y,
        },
        end: Point {
            x: corners[1].x,
            y: second_y,
        },
    }
}

/// Rounded rectangle: two (diameter, unknown) word pairs, width first.
/// Radii are half the diameters, capped at half the box.
pub fn round_rect(rec: &ByteReader, tail: usize, bounds: Rect) -> Option<ObjectKind> {
    let radius = |at: usize, limit: f32| -> Option<f32> {
        let half = f32::from(rec.i16_at(at)?) / 2.0;
        Some(half.min(limit / 2.0).max(0.0))
    };
    Some(ObjectKind::RoundRect {
        corner_width: radius(tail, bounds.width())?,
        corner_height: radius(tail + 4, bounds.height())?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn swaps_the_vertical_ends_of_a_line() {
        let corners = [Point { x: 0.0, y: 1.0 }, Point { x: 4.0, y: 3.0 }];
        let ObjectKind::Line { start, end } = line(corners, true) else {
            panic!("line expected")
        };
        assert_eq!((start, end), (Point { x: 0.0, y: 3.0 }, Point { x: 4.0, y: 1.0 }));
    }

    #[test]
    fn caps_round_corners_at_half_the_box() {
        let bytes = [0, 100, 0, 0, 0, 4, 0, 0];
        let bounds = Rect::from_corners(Point { x: 0.0, y: 0.0 }, Point { x: 10.0, y: 10.0 });
        let kind = round_rect(&ByteReader::new(&bytes), 0, bounds).unwrap();
        assert_eq!(
            kind,
            ObjectKind::RoundRect {
                corner_width: 5.0,
                corner_height: 2.0
            }
        );
    }
}
