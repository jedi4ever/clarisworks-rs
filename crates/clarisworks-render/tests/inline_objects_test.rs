//! Inline graphics whose zone holds several objects, or refers to what the file lacks or
//! to itself (ADR 0061): the line's box is the objects' union, missing parts are skipped and
//! cycles end.

#[path = "../../clarisworks/tests/support/mod.rs"]
mod support;

use clarisworks::{parse, Document, Encoding, ObjectKind, TokenKind, ZoneKind};
use clarisworks_render::build_pages;
use clarisworks_render::model::{Rect, RenderItem, RenderPage, ShapeGeometry};
use support::graphics::{graphics_zone, record, RecordSpec};
use support::layout::{text_zone_with_tokens, FRAME};
use support::styles::{document_start, PageSpec};
use support::tokens::TokenSpec;

const RECTANGLE: u8 = 3;
const GRAPHIC: u16 = 1;

fn rectangle(bounds: [f32; 4]) -> Vec<u8> {
    let mut spec = RecordSpec::new(RECTANGLE, bounds);
    spec.fill_color = 4;
    record(5, &spec)
}

/// Body "ab<object>cd" whose object is graphics zone 2 holding `objects`; `extra` follows.
fn body_with_inline(objects: &[Vec<u8>], extra: &[u8]) -> Document {
    let mut bytes = document_start(&PageSpec::letter(5));
    let token = TokenSpec::new(2, GRAPHIC, 2);
    bytes.extend_from_slice(&text_zone_with_tokens(5, 1, 0, b"ab\x03cd", &[token]));
    bytes.extend_from_slice(&graphics_zone(5, 2, objects));
    bytes.extend_from_slice(extra);
    parse(&bytes).unwrap()
}

fn pages(doc: &Document) -> Vec<RenderPage> {
    build_pages(doc, Encoding::MacRoman).unwrap()
}

/// The first body line's baseline, text and the x of "cd".
fn body_line(page: &RenderPage) -> (f32, String, f32) {
    let RenderItem::TextBlock(block) = page
        .items
        .iter()
        .find(|i| matches!(i, RenderItem::TextBlock(_)))
        .unwrap()
    else {
        unreachable!()
    };
    let line = &block.lines[0];
    let text = line.segments.iter().map(|s| s.text.as_str()).collect();
    let cd = line.segments.iter().find(|s| s.text == "cd").map_or(0.0, |s| s.x);
    (line.baseline, text, cd)
}

fn rectangles(page: &RenderPage) -> Vec<Rect> {
    let shapes = page.items.iter().filter_map(|item| match item {
        RenderItem::Shape(shape) => match shape.geometry {
            ShapeGeometry::Rectangle(rect) => Some(rect),
            _ => None,
        },
        _ => None,
    });
    shapes.collect()
}

fn inline_zone(doc: &mut Document) -> &mut clarisworks::GraphicsZone {
    doc.graphics.iter_mut().find(|z| z.zone_id == 2).unwrap()
}

#[test]
fn a_zone_without_a_stored_size_is_as_big_as_its_objects_together() {
    // Two rectangles (top, left, bottom, right): 0,0-20,10 and 10,30-40,50.
    let doc = body_with_inline(
        &[
            rectangle([0.0, 0.0, 20.0, 10.0]),
            rectangle([10.0, 30.0, 40.0, 50.0]),
        ],
        &[],
    );
    assert_eq!(
        doc.graphics.iter().find(|z| z.zone_id == 2).unwrap().page_size,
        None
    );
    let page = &pages(&doc)[0];
    let (baseline, text, cd_x) = body_line(page);
    assert_eq!(text, "abcd");
    let rects = rectangles(page);
    assert_eq!(rects.len(), 2, "{rects:?}");
    let left = rects.iter().map(|r| r.x).fold(f32::INFINITY, f32::min);
    let bottom = rects.iter().map(Rect::bottom).fold(0.0, f32::max);
    assert!(
        (cd_x - left - 50.0).abs() < 0.01,
        "50 points wide: {cd_x} {rects:?}"
    );
    assert!(
        (bottom - baseline).abs() < 0.01,
        "40 points tall, on the baseline"
    );
}

#[test]
fn parts_the_file_lacks_are_skipped_and_the_rest_drawn() {
    let objects = [0.0, 10.0, 20.0, 30.0, 40.0].map(|left| rectangle([0.0, left, 10.0, left + 10.0]));
    let mut doc = body_with_inline(&objects, &[]);
    let missing = [
        ObjectKind::Group { zone_id: 99 },
        ObjectKind::Picture {
            data_offset: Some(123_456),
        },
        ObjectKind::TextFrame {
            zone_id: 77,
            link_index: 0,
        },
        ObjectKind::Zone {
            zone_id: 55,
            link_index: 0,
            kind: ZoneKind::Table,
        },
    ];
    for (object, kind) in inline_zone(&mut doc).objects.iter_mut().zip(missing) {
        object.kind = kind;
    }
    let page = &pages(&doc)[0];
    assert_eq!(rectangles(page).len(), 1, "only the last rectangle is drawn");
    let (_, text, cd_x) = body_line(page);
    assert_eq!(text, "abcd");
    assert!(
        cd_x > rectangles(page)[0].right() - 0.01,
        "the object keeps its 50 points"
    );
}

#[test]
fn a_graphic_token_of_a_missing_zone_draws_nothing() {
    let mut doc = body_with_inline(&[rectangle([0.0, 0.0, 10.0, 10.0])], &[]);
    let body = doc.text_frames.iter_mut().find(|f| f.zone_id == 1).unwrap();
    body.tokens[0].kind = TokenKind::Graphic { zone_id: 9 };
    let page = &pages(&doc)[0];
    let RenderItem::TextBlock(block) = page
        .items
        .iter()
        .find(|i| matches!(i, RenderItem::TextBlock(_)))
        .unwrap()
    else {
        unreachable!()
    };
    let segments = &block.lines[0].segments;
    assert_eq!(segments.len(), 1, "no object in the line: {segments:?}");
    assert_eq!(
        (segments[0].text.as_str(), segments[0].inline.is_none()),
        ("abcd", true)
    );
}

#[test]
fn a_group_that_holds_itself_stops_after_eight_levels() {
    // A corrupt file: zone 2 groups zone 2. Each level draws its rectangle once, down to the
    // depth limit, instead of recursing until the stack overflows.
    let mut doc = body_with_inline(
        &[rectangle([0.0, 0.0, 10.0, 10.0]), rectangle([0.0, 0.0, 1.0, 1.0])],
        &[],
    );
    inline_zone(&mut doc).objects[1].kind = ObjectKind::Group { zone_id: 2 };
    assert_eq!(rectangles(&pages(&doc)[0]).len(), 9);
}

#[test]
fn an_inline_graphic_inside_its_own_text_box_ends_at_the_nesting_limit() {
    // Zone 2 shows text zone 3, whose text holds zone 2 inline again.
    let text_box = record(5, &RecordSpec::zone_link([0.0, 0.0, 30.0, 100.0], 3, 0));
    let inner = text_zone_with_tokens(5, 3, FRAME, b"x\x03", &[TokenSpec::new(1, GRAPHIC, 2)]);
    let doc = body_with_inline(&[text_box], &inner);
    let pages = pages(&doc);
    assert_eq!(pages.len(), 1);
    assert_eq!(body_line(&pages[0]).1, "abcd");
}
