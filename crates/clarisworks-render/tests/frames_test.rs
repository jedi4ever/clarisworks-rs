//! Frames, shapes and pictures placed by `Document::layout()` (hooks 7–9).

#[path = "../../clarisworks/tests/support/mod.rs"]
mod support;

use clarisworks::{parse, Encoding};
use clarisworks_render::build_pages;
use clarisworks_render::model::{RenderItem, RenderPage, ShapeGeometry};
use support::graphics::{graphics_zone, record, RecordSpec};
use support::layout::{text_zone, FRAME};
use support::styles::{document_start, PageSpec};

const RECTANGLE: u8 = 3;
const LINE: u8 = 2;

fn zone_link(zone_id: u16, bounds: [f32; 4]) -> Vec<u8> {
    record(5, &RecordSpec::zone_link(bounds, zone_id, 0))
}

fn filled_rectangle(bounds: [f32; 4]) -> Vec<u8> {
    let mut spec = RecordSpec::new(RECTANGLE, bounds);
    spec.fill_color = 4; // yellow in the default palette
    record(5, &spec)
}

fn pages(bytes: &[u8]) -> Vec<RenderPage> {
    build_pages(&parse(bytes).unwrap(), Encoding::MacRoman).unwrap()
}

fn texts(page: &RenderPage) -> Vec<String> {
    page.items
        .iter()
        .filter_map(|item| match item {
            RenderItem::TextBlock(block) => Some(
                block
                    .lines
                    .iter()
                    .flat_map(|l| l.segments.iter().map(|s| s.text.clone()))
                    .collect::<String>(),
            ),
            _ => None,
        })
        .collect()
}

/// A landscape word-processing page: body text, a filled band behind it, a line and a
/// text box from a page-level graphics zone.
fn word_processing_with_shapes() -> Vec<u8> {
    let mut spec = PageSpec::letter(5);
    spec.size = (595, 842);
    let mut bytes = document_start(&spec);
    bytes.extend_from_slice(&text_zone(5, 1, 0, b"body text"));
    let line = record(5, &RecordSpec::new(LINE, [100.0, 10.0, 300.0, 10.0]));
    let objects = [
        filled_rectangle([0.0, 0.0, 30.0, 500.0]),
        line,
        zone_link(7, [40.0, 20.0, 80.0, 220.0]),
    ];
    bytes.extend_from_slice(&graphics_zone(5, 2, &objects));
    bytes.extend_from_slice(&text_zone(5, 7, FRAME, b"title box"));
    bytes
}

#[test]
fn word_processing_shapes_are_drawn_behind_the_body_text() {
    let pages = pages(&word_processing_with_shapes());
    assert_eq!(pages.len(), 1);
    let page = &pages[0];
    let band = page
        .items
        .iter()
        .position(
            |item| matches!(item, RenderItem::Shape(s) if matches!(s.geometry, ShapeGeometry::Rectangle(_))),
        )
        .expect("the band is drawn");
    let RenderItem::Shape(shape) = &page.items[band] else {
        unreachable!()
    };
    let fill = shape.fill.expect("filled");
    assert_eq!((fill.red, fill.green, fill.blue), (0xff, 0xff, 0x00));
    let body = page
        .items
        .iter()
        .position(|item| matches!(item, RenderItem::TextBlock(b) if b.lines.iter().any(|l| l.segments.iter().any(|s| s.text.contains("body")))))
        .expect("body text");
    assert!(band < body, "background shapes come before the body text");
    assert!(page.items.iter().any(
        // A line prints as the area its pen sweeps (ADR 0077).
        |item| matches!(item, RenderItem::Shape(s) if matches!(s.geometry, ShapeGeometry::Polyline { closed: true, .. }))
    ));
}

#[test]
fn a_word_processing_text_box_prints_its_fill() {
    // Synthetic `ds_box_wp` (ADR 0077): AppleWorks prints a text box's yellow fill and blue
    // border over the page's drawing layer in a word-processing document too.
    let mut bytes = document_start(&PageSpec::letter(5));
    bytes.extend_from_slice(&text_zone(5, 1, 0, b"body text"));
    let mut text_box = RecordSpec::zone_link([40.0, 20.0, 80.0, 220.0], 7, 0);
    text_box.fill_color = 4; // yellow in the default palette
    bytes.extend_from_slice(&graphics_zone(5, 2, &[record(5, &text_box)]));
    bytes.extend_from_slice(&text_zone(5, 7, FRAME, b"title box"));
    let pages = pages(&bytes);
    let yellow = pages[0].items.iter().any(|item| {
        matches!(item, RenderItem::Shape(s) if s.fill.is_some_and(|f| (f.red, f.green, f.blue) == (0xff, 0xff, 0x00)))
    });
    assert!(yellow, "{:?}", pages[0].items);
}

#[test]
fn text_boxes_are_placed_in_their_frame_and_not_flowed() {
    let pages = pages(&word_processing_with_shapes());
    let all = texts(&pages[0]).join("|");
    assert_eq!(all.matches("title box").count(), 1, "{all}");
    let frame = pages[0]
        .items
        .iter()
        .find_map(|item| match item {
            RenderItem::TextBlock(b)
                if b.lines
                    .iter()
                    .any(|l| l.segments.iter().any(|s| s.text.contains("title"))) =>
            {
                Some(b.rect)
            }
            _ => None,
        })
        .unwrap();
    // Margins of PageSpec::letter: top 72, left 54; text gets a fifth more height.
    assert_eq!(
        (frame.x, frame.y, frame.width, frame.height),
        (74.0, 112.0, 200.0, 40.0 * 1.2 + 4.0)
    );
}

#[test]
fn a_body_shown_in_linked_column_frames_flows_through_them() {
    let mut bytes = document_start(&PageSpec::letter(5));
    bytes.extend_from_slice(&text_zone(5, 1, 0, b"first\rsecond"));
    // Two frames of the body (link 0 and 1), side by side; each holds one short line.
    let left = RecordSpec::zone_link([0.0, 0.0, 14.0, 200.0], 1, 0);
    let right = RecordSpec::zone_link([0.0, 250.0, 14.0, 450.0], 1, 1);
    bytes.extend_from_slice(&graphics_zone(5, 2, &[record(5, &left), record(5, &right)]));
    let pages = pages(&bytes);
    let blocks: Vec<(f32, String)> = pages[0]
        .items
        .iter()
        .filter_map(|item| match item {
            RenderItem::TextBlock(b) => Some((
                b.rect.x,
                b.lines
                    .iter()
                    .flat_map(|l| l.segments.iter().map(|s| s.text.clone()))
                    .collect(),
            )),
            _ => None,
        })
        .collect();
    assert_eq!(
        blocks,
        [(54.0, "first".to_string()), (304.0, "second".to_string())]
    );
}

#[test]
fn a_drawing_places_its_text_boxes_instead_of_flowing_them() {
    let mut bytes = support::header(5, 0, 512);
    bytes.extend_from_slice(&graphics_zone(5, 1, &[zone_link(7, [10.0, 10.0, 50.0, 200.0])]));
    bytes.extend_from_slice(&text_zone(5, 7, FRAME, b"label"));
    let pages = pages(&bytes);
    assert_eq!(texts(&pages[0]).join("|").matches("label").count(), 1);
    for len in (0..bytes.len()).step_by(11) {
        if let Ok(doc) = parse(&bytes[..len]) {
            let _ = build_pages(&doc, Encoding::MacRoman);
        }
    }
}
