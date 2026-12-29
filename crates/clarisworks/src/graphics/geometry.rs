//! Points and rectangles in points (1/72 inch), as `f32`.
//!
//! The file stores coordinates as 32-bit fixed point with 8 fraction bits
//! (value / 256), vertical coordinate first (`docs/format/graphics.md`).

use crate::byte_reader::ByteReader;
use serde::Serialize;

/// A position in points; `y` grows downwards.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Point {
    /// Horizontal position.
    pub x: f32,
    /// Vertical position (grows downwards).
    pub y: f32,
}

/// An axis-aligned rectangle in points, normalised so `left <= right` and `top <= bottom`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Rect {
    /// Left edge.
    pub left: f32,
    /// Top edge.
    pub top: f32,
    /// Right edge.
    pub right: f32,
    /// Bottom edge.
    pub bottom: f32,
}

impl Rect {
    /// Builds a rectangle from two corners given in any order.
    #[must_use]
    pub fn from_corners(a: Point, b: Point) -> Rect {
        Rect {
            left: a.x.min(b.x),
            top: a.y.min(b.y),
            right: a.x.max(b.x),
            bottom: a.y.max(b.y),
        }
    }

    /// `right - left`.
    #[must_use]
    pub fn width(&self) -> f32 {
        self.right - self.left
    }

    /// `bottom - top`.
    #[must_use]
    pub fn height(&self) -> f32 {
        self.bottom - self.top
    }

    /// The same rectangle moved by `(dx, dy)`.
    #[must_use]
    pub fn translated(&self, dx: f32, dy: f32) -> Rect {
        Rect {
            left: self.left + dx,
            top: self.top + dy,
            right: self.right + dx,
            bottom: self.bottom + dy,
        }
    }
}

/// Reads one 24.8 fixed-point coordinate.
// A 24-bit integer part fits an f32 mantissa; drawing coordinates are far smaller.
#[allow(clippy::cast_precision_loss)]
pub fn read_fixed(reader: &ByteReader, offset: usize) -> Option<f32> {
    Some(reader.i32_at(offset)? as f32 / 256.0)
}

/// Reads a point stored as y then x.
pub fn read_point(reader: &ByteReader, offset: usize) -> Option<Point> {
    Some(Point {
        y: read_fixed(reader, offset)?,
        x: read_fixed(reader, offset.checked_add(4)?)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_fixed_point_coordinates_y_first() {
        let bytes = [0, 0, 0x21, 0x80, 0xff, 0xff, 0xff, 0x00];
        let point = read_point(&ByteReader::new(&bytes), 0).unwrap();
        assert_eq!(point, Point { x: -1.0, y: 33.5 });
        assert!(read_point(&ByteReader::new(&bytes[..7]), 0).is_none());
    }

    #[test]
    fn normalises_corners() {
        let rect = Rect::from_corners(Point { x: 5.0, y: 1.0 }, Point { x: 2.0, y: 4.0 });
        assert_eq!(
            (rect.left, rect.top, rect.width(), rect.height()),
            (2.0, 1.0, 3.0, 3.0)
        );
    }
}
