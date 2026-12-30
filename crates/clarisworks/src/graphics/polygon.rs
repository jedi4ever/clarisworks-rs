//! Polygon vertex blocks (libmwaw `PolygonData`, `ClarisWksGraph::readPolygonData`).
//!
//! A struct block: length, point count, …, point size, header size, then
//! one entry per vertex: y, x (24.8 fixed, relative to the object's
//! top-left corner) and, when entries are 26 bytes or more, two control
//! points and a flag word whose top two bits ≥ 2 mark a smooth vertex.

use crate::byte_reader::ByteReader;
use crate::graphics::geometry::{read_point, Point};
use crate::graphics::object::PolygonPoint;

/// Smallest entry: one point.
const MIN_POINT_SIZE: usize = 8;
/// Entries this long carry control points and flags.
const CURVE_POINT_SIZE: usize = 26;
const SMOOTH_TYPE: u16 = 2;

/// Reads the vertices of the struct block `body` (without its length word),
/// moving them by `origin`. `None` when the struct does not validate.
pub fn parse_polygon(body: &[u8], origin: Point) -> Option<Vec<PolygonPoint>> {
    if body.is_empty() {
        return Some(vec![]);
    }
    let reader = ByteReader::new(body);
    let count = usize::from(reader.u16_at(0)?);
    let point_size = usize::from(reader.u16_at(6)?);
    let header_size = usize::from(reader.u16_at(8)?);
    if count > 0 && point_size < MIN_POINT_SIZE {
        return None;
    }
    let start = 12 + header_size;
    if start + count.checked_mul(point_size)? > body.len() {
        return None;
    }
    let shift = |p: Point| Point {
        x: p.x + origin.x,
        y: p.y + origin.y,
    };
    let mut points = Vec::with_capacity(count);
    for at in (0..count).map(|i| start + i * point_size) {
        let position = shift(read_point(&reader, at)?);
        let mut point = PolygonPoint {
            at: position,
            control_before: position,
            control_after: position,
            smooth: false,
        };
        if point_size >= CURVE_POINT_SIZE {
            point.control_before = shift(read_point(&reader, at + 8)?);
            point.control_after = shift(read_point(&reader, at + 16)?);
            point.smooth = reader.u16_at(at + 24)? >> 14 >= SMOOTH_TYPE;
        }
        points.push(point);
    }
    Some(points)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_empty_block_has_no_points_and_tiny_entries_are_refused() {
        let origin = Point { x: 0.0, y: 0.0 };
        assert_eq!(parse_polygon(&[], origin), Some(vec![]));
        let body = [0, 1, 0xff, 0xff, 0, 0, 0, 4, 0, 0, 0, 1, 0, 0, 0, 0];
        assert_eq!(parse_polygon(&body, origin), None);
    }

    #[test]
    fn reads_plain_points_relative_to_the_origin() {
        let mut body = vec![0, 2, 0xff, 0xff, 0, 0, 0, 8, 0, 0, 0, 1];
        body.extend_from_slice(&[0, 0, 1, 0, 0, 0, 2, 0]); // y 1, x 2
        body.extend_from_slice(&[0, 0, 3, 0, 0, 0, 4, 0]);
        let points = parse_polygon(&body, Point { x: 10.0, y: 20.0 }).unwrap();
        assert_eq!(points[1].at, Point { x: 14.0, y: 23.0 });
        assert!(!points[0].smooth);
        assert!(parse_polygon(&body[..body.len() - 1], Point { x: 0.0, y: 0.0 }).is_none());
    }
}
