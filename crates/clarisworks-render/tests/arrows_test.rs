//! Lines with arrow heads (zone-type bit 0x80: a head at the end).

#[path = "../../clarisworks/tests/support/mod.rs"]
mod support;

use clarisworks::{parse, Encoding};
use clarisworks_render::build_pages;
use clarisworks_render::model::{RenderItem, ShapeGeometry};
use support::graphics::{graphics_zone, record, RecordSpec};
use support::layout::text_zone;
use support::styles::{document_start, PageSpec};

const LINE: u8 = 2;

#[test]
fn a_line_with_an_end_arrow_gets_a_filled_head_at_its_end() {
    let mut bytes = document_start(&PageSpec::letter(5));
    bytes.extend_from_slice(&text_zone(5, 1, 0, b"body"));
    let mut spec = RecordSpec::new(LINE, [100.0, 10.0, 100.0, 300.0]);
    spec.zone_type = 0x80;
    bytes.extend_from_slice(&graphics_zone(5, 2, &[record(5, &spec)]));
    let pages = build_pages(&parse(&bytes).unwrap(), Encoding::MacRoman).unwrap();
    let mut line_end = None;
    let mut heads = Vec::new();
    for item in &pages[0].items {
        if let RenderItem::Shape(shape) = item {
            match &shape.geometry {
                ShapeGeometry::Line { to, .. } => line_end = Some(*to),
                ShapeGeometry::Polyline { points, closed: true } if shape.fill.is_some() => {
                    heads.push(points[0]);
                }
                _ => {}
            }
        }
    }
    let end = line_end.expect("the line");
    assert_eq!(heads, vec![end], "one head, its tip on the line's end");
}
