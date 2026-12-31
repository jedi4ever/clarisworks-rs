//! Inline graphics: a `Graphic` token's zone is drawn in the text line at the token's
//! position, bottom on the baseline, instead of flowing after the body.

#[path = "../../clarisworks/tests/support/mod.rs"]
mod support;

use clarisworks::{parse, Encoding};
use clarisworks_render::build_pages;
use clarisworks_render::model::{Rect, RenderItem, RenderPage, ShapeGeometry};
use support::graphics::{graphics_zone, group_data, picture_blocks, record, RecordSpec};
use support::layout::{text_zone, text_zone_with_tokens, FRAME};
use support::pict::pict_v2;
use support::styles::{document_start, PageSpec};
use support::tokens::TokenSpec;

const RECTANGLE: u8 = 3;
const PICTURE: u8 = 8;
const GRAPHIC: u16 = 1;

/// Body "ab<object>cd" whose object (zone 2) holds `objects` (+ `data` after the zone).
fn body_with_inline(objects: &[Vec<u8>], data: &[u8]) -> Vec<u8> {
    let mut bytes = document_start(&PageSpec::letter(5));
    let token = TokenSpec::new(2, GRAPHIC, 2);
    bytes.extend_from_slice(&text_zone_with_tokens(5, 1, 0, b"ab\x03cd", &[token]));
    bytes.extend_from_slice(&graphics_zone(5, 2, objects));
    bytes.extend_from_slice(data);
    bytes
}

fn pages(bytes: &[u8]) -> Vec<RenderPage> {
    build_pages(&parse(bytes).unwrap(), Encoding::MacRoman).unwrap()
}

fn body_line(page: &RenderPage) -> (f32, String, f32) {
    page.items
        .iter()
        .find_map(|item| match item {
            RenderItem::TextBlock(block) => block.lines.first().map(|line| {
                let text: String = line.segments.iter().map(|s| s.text.as_str()).collect();
                let cd = line.segments.iter().find(|s| s.text == "cd").map_or(0.0, |s| s.x);
                (line.baseline, text, cd)
            }),
            _ => None,
        })
        .expect("body text")
}

fn rectangles(page: &RenderPage) -> Vec<Rect> {
    page.items
        .iter()
        .filter_map(|item| match item {
            RenderItem::Shape(shape) => match shape.geometry {
                ShapeGeometry::Rectangle(rect) => Some(rect),
                _ => None,
            },
            RenderItem::Image(image) => Some(image.rect),
            _ => None,
        })
        .collect()
}

#[test]
fn an_inline_shape_sits_in_the_line_on_the_baseline() {
    let mut spec = RecordSpec::new(RECTANGLE, [0.0, 0.0, 60.0, 40.0]);
    spec.fill_color = 4;
    let pages = pages(&body_with_inline(&[record(5, &spec)], &[]));
    assert_eq!(pages.len(), 1);
    let (baseline, text, cd_x) = body_line(&pages[0]);
    assert_eq!(text, "abcd", "the object character is not drawn");
    let rects = rectangles(&pages[0]);
    assert_eq!(rects.len(), 1, "{rects:?}");
    let rect = rects[0];
    assert!((rect.width - 40.0).abs() < 0.01 && (rect.height - 60.0).abs() < 0.01);
    assert!((rect.bottom() - baseline).abs() < 0.01, "bottom on the baseline");
    assert!(
        (cd_x - rect.right()).abs() < 0.01,
        "the text continues after the object"
    );
}

/// Sets the stored size (the page record's width and height) of the graphics zone that
/// starts at `zone` in `bytes`.
fn set_zone_size(bytes: &mut [u8], zone: usize, width: i32, height: i32) {
    let page_record = zone + 92 - 42;
    bytes[page_record + 8..page_record + 12].copy_from_slice(&width.to_be_bytes());
    bytes[page_record + 12..page_record + 16].copy_from_slice(&height.to_be_bytes());
}

#[test]
fn an_inline_graphic_is_as_big_as_its_zone_s_stored_size_from_the_zone_origin() {
    // Public "Job Application" radio buttons: an oval at (2, 2)–(9, 9) in a zone stored
    // 10 × 10; AppleWorks's line holds a 10-point box (double spacing steps 3 + 10 + 10).
    let mut spec = RecordSpec::new(RECTANGLE, [2.0, 2.0, 9.0, 9.0]);
    spec.fill_color = 4;
    let mut bytes = body_with_inline(&[record(5, &spec)], &[]);
    let zone = bytes
        .windows(4)
        .rposition(|w| w == b"DSET")
        .expect("the inline zone");
    set_zone_size(&mut bytes, zone, 10, 10);
    let pages = pages(&bytes);
    let (baseline, _, cd_x) = body_line(&pages[0]);
    let rect = rectangles(&pages[0])[0];
    assert!(
        (rect.height - 7.0).abs() < 0.01,
        "drawn at its own size: {rect:?}"
    );
    assert!(
        (rect.bottom() - (baseline - 1.0)).abs() < 0.01,
        "the zone's 10-point box stands on the baseline: {rect:?} {baseline}"
    );
    assert!(
        (cd_x - (rect.x - 2.0 + 10.0)).abs() < 0.01,
        "10 points wide: {cd_x} {rect:?}"
    );
}

#[test]
fn an_inline_graphic_s_box_holds_its_pen_outside_the_bounds() {
    // AppleWorks 6, pasted into text (`inline_specs.py`): a rectangle at (1, 1)-(11, 11) with
    // a 1-point pen in a zone stored 11 x 11 stands 12 points tall and wide; with a 3-point
    // pen at (2, 2)-(12, 12) in 13 x 13, 14.
    for (pen, corner, stored, box_) in [(1, 1.0, 11, 12.0), (3, 2.0, 13, 14.0), (0, 0.0, 10, 10.0)] {
        let mut spec = RecordSpec::new(RECTANGLE, [corner, corner, corner + 10.0, corner + 10.0]);
        (spec.fill_color, spec.line_width) = (4, pen);
        let mut bytes = body_with_inline(&[record(5, &spec)], &[]);
        let zone = bytes
            .windows(4)
            .rposition(|w| w == b"DSET")
            .expect("the inline zone");
        set_zone_size(&mut bytes, zone, stored, stored);
        let pages = pages(&bytes);
        let (baseline, _, cd_x) = body_line(&pages[0]);
        let rect = rectangles(&pages[0])[0];
        let (tall, wide) = (baseline - (rect.y - corner), cd_x - (rect.x - corner));
        let close = (tall - box_).abs() < 0.01 && (wide - box_).abs() < 0.01;
        assert!(close, "pen {pen}: {rect:?} {baseline} {cd_x}");
    }
}

#[test]
fn an_inline_picture_is_drawn_at_its_frame_size_and_not_flowed_again() {
    let pict = pict_v2(80, 50);
    let picture = record(5, &RecordSpec::new(PICTURE, [0.0, 0.0, 25.0, 40.0]));
    let data = group_data(&[picture_blocks(&pict)]);
    let pages = pages(&body_with_inline(&[picture], &data));
    assert_eq!(pages.len(), 1);
    let rects = rectangles(&pages[0]);
    assert_eq!(rects.len(), 1, "drawn once: {rects:?}");
    assert!((rects[0].width - 40.0).abs() < 0.01 && (rects[0].height - 25.0).abs() < 0.01);
}

#[test]
fn a_text_box_inside_an_inline_group_is_laid_out_in_its_frame() {
    let text_box = record(5, &RecordSpec::zone_link([0.0, 0.0, 30.0, 100.0], 3, 0));
    let mut bytes = body_with_inline(&[text_box], &[]);
    bytes.extend_from_slice(&text_zone(5, 3, FRAME, b"Inside"));
    let pages = pages(&bytes);
    assert_eq!(pages.len(), 1);
    let (baseline, _, _) = body_line(&pages[0]);
    let inside = pages[0]
        .items
        .iter()
        .find_map(|item| match item {
            RenderItem::TextBlock(block) => block
                .lines
                .iter()
                .find(|line| line.segments.iter().any(|s| s.text == "Inside"))
                .map(|line| (block.rect, line.baseline)),
            _ => None,
        })
        .expect("the text box's text is drawn");
    let (rect, inside_baseline) = inside;
    let count: usize = pages
        .iter()
        .flat_map(|page| &page.items)
        .map(|item| match item {
            RenderItem::TextBlock(block) => block
                .lines
                .iter()
                .flat_map(|line| &line.segments)
                .filter(|s| s.text == "Inside")
                .count(),
            _ => 0,
        })
        .sum();
    assert_eq!(count, 1, "drawn once, not flowed again");
    assert!(
        (rect.y - (baseline - 30.0)).abs() < 0.01,
        "top of the object: {rect:?}"
    );
    assert!(
        inside_baseline < baseline,
        "inside the object, above the line's baseline"
    );
}
