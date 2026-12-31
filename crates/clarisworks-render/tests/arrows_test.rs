//! Lines with arrow heads (zone-type bits 0x40 start, 0x80 end) and arcs.

#[path = "../../clarisworks/tests/support/mod.rs"]
mod support;

use clarisworks::{parse, Encoding};
use clarisworks_render::build_pages;
use clarisworks_render::model::{RenderItem, ShapeGeometry};
use clarisworks_render::model::{RenderPage, ShapeItem};
use support::graphics::{graphics_zone, group_data, polygon_block, record, RecordSpec};
use support::layout::text_zone;
use support::styles::{document_start, PageSpec};

const LINE: u8 = 2;
const RECTANGLE: u8 = 3;
const ARC: u8 = 6;
const POLYGON: u8 = 7;

#[test]
fn a_line_with_an_end_arrow_gets_a_filled_head_at_its_end() {
    let mut bytes = document_start(&PageSpec::letter(5));
    bytes.extend_from_slice(&text_zone(5, 1, 0, b"body"));
    let mut spec = RecordSpec::new(LINE, [100.0, 10.0, 100.0, 300.0]);
    spec.zone_type = 0x80;
    bytes.extend_from_slice(&graphics_zone(5, 2, &[record(5, &spec)]));
    let pages = build_pages(&parse(&bytes).unwrap(), Encoding::MacRoman).unwrap();
    // The line prints as the area its pen sweeps (ADR 0077), so it is a filled outline too.
    let filled: Vec<(f32, f32)> = pages[0]
        .items
        .iter()
        .filter_map(|item| match item {
            RenderItem::Shape(shape) => match &shape.geometry {
                ShapeGeometry::Polyline { points, closed: true } if shape.fill.is_some() => Some(points[0]),
                _ => None,
            },
            _ => None,
        })
        .collect();
    // The end (300, 100) sits at the margins (54, 72); the pen-1 centre line half a point up
    // and left.
    assert_eq!(filled.len(), 2, "the line and one head: {filled:?}");
    assert!(
        filled.contains(&(353.5, 171.5)),
        "the head's tip on the line's end: {filled:?}"
    );
}

/// The shapes of page 1 of a word-processing page with `records` (and the data after them)
/// in its page-level graphics zone.
fn shapes(records: &[Vec<u8>], data: &[u8]) -> Vec<ShapeItem> {
    let mut bytes = document_start(&PageSpec::letter(5));
    bytes.extend_from_slice(&text_zone(5, 1, 0, b"body"));
    bytes.extend_from_slice(&graphics_zone(5, 2, records));
    bytes.extend_from_slice(data);
    let pages: Vec<RenderPage> = build_pages(&parse(&bytes).unwrap(), Encoding::MacRoman).unwrap();
    pages[0]
        .items
        .iter()
        .filter_map(|item| match item {
            RenderItem::Shape(shape) => Some(shape.clone()),
            _ => None,
        })
        .collect()
}

fn heads(shapes: &[ShapeItem]) -> Vec<(f32, f32)> {
    shapes
        .iter()
        .filter_map(|s| match &s.geometry {
            ShapeGeometry::Polyline { points, closed: true } if s.fill.is_some() => Some(points[0]),
            _ => None,
        })
        .collect()
}

#[test]
fn an_open_polygon_gets_heads_on_both_ends_and_closed_shapes_get_none() {
    let mut polygon = RecordSpec::new(POLYGON, [100.0, 50.0, 140.0, 150.0]);
    polygon.zone_type = 0xc0;
    let data = group_data(&[polygon_block(&[(0.0, 0.0), (50.0, 20.0), (100.0, 40.0)], false)]);
    let found = heads(&shapes(&[record(5, &polygon)], &data));
    // The page-level zone sits at the page margins (54, 72); the pen-1 line hangs half a
    // point up and left (ADR 0077).
    assert_eq!(
        found,
        [(103.5, 171.5), (203.5, 211.5)],
        "tips on the first and last vertices"
    );
    let mut boxed = RecordSpec::new(RECTANGLE, [100.0, 50.0, 140.0, 150.0]);
    boxed.zone_type = 0xc0;
    assert_eq!(heads(&shapes(&[record(5, &boxed)], &[])), vec![]);
}

fn arc(fill_pattern: u8) -> Vec<u8> {
    let mut spec = RecordSpec::new(ARC, [100.0, 100.0, 200.0, 300.0]);
    spec.fill_pattern = fill_pattern;
    spec.fill_color = 4;
    // Start at 90 degrees (3 o'clock), sweep a quarter turn clockwise.
    spec.tail = [90i16, 90].iter().flat_map(|v| v.to_be_bytes()).collect();
    record(5, &spec)
}

#[test]
fn an_arc_is_a_curve_from_its_start_angle_closed_through_the_centre_when_filled() {
    let filled = shapes(&[arc(2)], &[]);
    let ShapeGeometry::Polyline { points, closed: true } = &filled[0].geometry else {
        panic!("a closed wedge: {:?}", filled[0].geometry)
    };
    let near = |a: (f32, f32), b: (f32, f32)| (a.0 - b.0).abs() < 0.01 && (a.1 - b.1).abs() < 0.01;
    // Centre (254, 222) on the page (the zone sits at the margins, 54 and 72), radii 100 x 50:
    // 90 degrees is the right edge, 180 the bottom; the pen-1 outline hangs half a point up
    // and left (ADR 0077).
    assert!(near(points[0], (353.5, 221.5)), "{:?}", points[0]);
    assert!(
        near(points[points.len() - 2], (253.5, 271.5)),
        "{:?}",
        points[points.len() - 2]
    );
    assert!(
        near(points[points.len() - 1], (253.5, 221.5)),
        "ends at the centre"
    );
    let open = shapes(&[arc(1)], &[]);
    assert!(
        matches!(&open[0].geometry, ShapeGeometry::Polyline { closed: false, points } if near(*points.last().unwrap(), (253.5, 271.5)))
    );
}
