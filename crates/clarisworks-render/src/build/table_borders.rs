//! Cell borders: the lines a cell format draws on the cell's sides (`CellFormat::borders`;
//! emulator prints: black hairlines on exactly the sides whose bit is set, left 1, top 2,
//! right 4, bottom 8, e.g. the public Break-Even Analysis's ruled total rows). AppleWorks's
//! PostScript strokes them with `.008 lw`, the thinnest line the printer draws (one device
//! pixel), not a 1-point pen (`Launch Schedule`, `Event Budget`).

use crate::model::{Rect, RenderItem, ShapeGeometry, ShapeItem};
use crate::style::Rgb;
use clarisworks::{BORDER_BOTTOM, BORDER_LEFT, BORDER_RIGHT, BORDER_TOP};

/// Width of a border line in points: a QuickDraw hairline, drawn one device pixel wide by
/// every writer (PDF viewers; HTML and SVG through `svg::stroke_width`).
const BORDER_WIDTH: f32 = 1.0 / 64.0;

/// The border lines of a cell occupying `rect`.
#[must_use]
pub fn border_lines(borders: u8, rect: Rect) -> Vec<RenderItem> {
    let (left, top, right, bottom) = (rect.x, rect.y, rect.right(), rect.bottom());
    [
        (BORDER_LEFT, (left, top), (left, bottom)),
        (BORDER_TOP, (left, top), (right, top)),
        (BORDER_RIGHT, (right, top), (right, bottom)),
        (BORDER_BOTTOM, (left, bottom), (right, bottom)),
    ]
    .into_iter()
    .filter(|(bit, _, _)| borders & bit != 0)
    .map(|(_, from, to)| {
        RenderItem::Shape(ShapeItem {
            geometry: ShapeGeometry::Line { from, to },
            fill: None,
            stroke: Some(Rgb {
                red: 0,
                green: 0,
                blue: 0,
            }),
            stroke_width: BORDER_WIDTH,
            gradient: None,
            fill_pattern: None,
            stroke_pattern: None,
            rotation: None,
        })
    })
    .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn draws_only_the_sides_whose_bit_is_set() {
        let rect = Rect {
            x: 10.0,
            y: 20.0,
            width: 30.0,
            height: 40.0,
        };
        let lines: Vec<_> = border_lines(BORDER_TOP | BORDER_RIGHT, rect)
            .into_iter()
            .map(|item| match item {
                RenderItem::Shape(ShapeItem {
                    geometry: ShapeGeometry::Line { from, to },
                    ..
                }) => (from, to),
                _ => panic!("a line"),
            })
            .collect();
        assert_eq!(
            lines,
            vec![((10.0, 20.0), (40.0, 20.0)), ((40.0, 20.0), (40.0, 60.0))]
        );
        assert_eq!(border_lines(0, rect).len(), 0);
    }

    #[test]
    fn borders_print_as_hairlines() {
        let rect = Rect {
            x: 0.0,
            y: 0.0,
            width: 10.0,
            height: 10.0,
        };
        for item in border_lines(15, rect) {
            let RenderItem::Shape(shape) = item else {
                panic!("a line")
            };
            assert!(shape.stroke_width < 0.1, "{}", shape.stroke_width);
        }
    }
}
