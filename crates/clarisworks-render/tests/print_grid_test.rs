//! Objects print on whole points (ADR 0077): AppleWorks truncates every edge to the whole
//! point at or before it and hangs an odd pen half a point up and left (synthetic `ds_frac_*`
//! drawings: rectangles at 100, 100.25, 100.5 and 100.75 all print at 100, a pen-1 frame
//! `[100, 200]` as `99.5 … 100 … rS`); a line prints as the area its square pen sweeps.

#[path = "../../clarisworks/tests/support/mod.rs"]
mod support;

use clarisworks::{parse, Encoding};
use clarisworks_render::build_pages;
use clarisworks_render::model::{Rect, RenderItem, ShapeGeometry};
use support::graphics::{graphics_zone, record, RecordSpec};
use support::kind_offset;
use support::styles::{document_start, PageSpec};

/// The shapes of a generation-5 drawing whose zone 1 holds `records` (margins left 54, top 72).
fn shapes(records: &[RecordSpec]) -> Vec<ShapeGeometry> {
    let mut bytes = document_start(&PageSpec::letter(5));
    bytes[kind_offset(5)] = 0;
    let records: Vec<Vec<u8>> = records.iter().map(|r| record(5, r)).collect();
    bytes.extend_from_slice(&graphics_zone(5, 1, &records));
    let pages = build_pages(&parse(&bytes).unwrap(), Encoding::MacRoman).unwrap();
    pages[0]
        .items
        .iter()
        .filter_map(|item| match item {
            RenderItem::Shape(shape) => Some(shape.geometry.clone()),
            _ => None,
        })
        .collect()
}

fn rect(x: f32, y: f32, width: f32, height: f32) -> ShapeGeometry {
    ShapeGeometry::Rectangle(Rect { x, y, width, height })
}

#[test]
fn fractional_bounds_print_on_the_whole_point_before_them() {
    // top, left, bottom, right
    let mut pen1 = RecordSpec::new(3, [120.25, 100.5, 170.75, 200.5]);
    pen1.line_width = 1;
    let mut pen2 = RecordSpec::new(3, [120.75, 250.25, 170.5, 350.75]);
    pen2.line_width = 2;
    let found = shapes(&[pen1, pen2]);
    // Pen 1: [100, 120, 200, 170] framed half a point up and left (AppleWorks: 99.5 119.5).
    assert!(
        found.contains(&rect(54.0 + 99.5, 72.0 + 119.5, 100.0, 50.0)),
        "{found:?}"
    );
    // Pen 2: centred on the whole points.
    assert!(
        found.contains(&rect(54.0 + 250.0, 72.0 + 120.0, 100.0, 50.0)),
        "{found:?}"
    );
}

#[test]
fn a_line_prints_as_the_area_its_pen_sweeps() {
    // A record of type 2 (line) stores its ends as the bounds' corners: here (1, 364.75) to
    // (533.75, 364.75), on whole points (1, 364) to (533, 364); the pen-1 square covers the
    // point up and left of each end (synthetic `ds_lines`: `201 99 119.5 @c`).
    let mut line = RecordSpec::new(2, [364.75, 1.0, 364.75, 533.75]);
    line.line_width = 1;
    let found = shapes(&[line]);
    let ShapeGeometry::Polyline { points, closed: true } = &found[0] else {
        panic!("{found:?}");
    };
    let xs = points.iter().map(|p| p.0);
    let ys = points.iter().map(|p| p.1);
    assert_eq!(xs.clone().fold(f32::INFINITY, f32::min), 54.0 + 0.0);
    assert_eq!(xs.fold(f32::NEG_INFINITY, f32::max), 54.0 + 533.0);
    assert_eq!(ys.clone().fold(f32::INFINITY, f32::min), 72.0 + 363.0);
    assert_eq!(ys.fold(f32::NEG_INFINITY, f32::max), 72.0 + 364.0);
}

#[test]
fn a_pdf_line_has_square_caps() {
    use clarisworks_render::model::{PageSize, RenderPage, ShapeItem};
    use clarisworks_render::style::Rgb;
    let line = ShapeItem {
        geometry: ShapeGeometry::Line {
            from: (10.0, 10.0),
            to: (100.0, 10.0),
        },
        fill: None,
        stroke: Some(Rgb::BLACK),
        stroke_width: 6.0,
        gradient: None,
        fill_pattern: None,
        stroke_pattern: None,
        rotation: None,
    };
    let page = RenderPage {
        size: PageSize {
            width: 612.0,
            height: 792.0,
        },
        items: vec![RenderItem::Shape(line)],
        clip: None,
    };
    let pdf = clarisworks_render::write_pdf(&[page]).unwrap();
    let doc = lopdf::Document::load_mem(&pdf).expect("PDF parses");
    let page_id = *doc.get_pages().values().next().expect("one page");
    let content = String::from_utf8_lossy(&doc.get_page_content(page_id)).into_owned();
    // `2 J`: projecting square caps, half the pen past each end (public `Class Seating Chart`).
    assert!(content.contains("2 J"), "{content}");
}
