//! A frame's own fill and border are drawn behind what it shows (text boxes, other
//! zones), as AppleWorks prints them (public `Job Application`: blue bars are text frames
//! with a solid blue fill; `Business Plan`: label frames with a white fill and a border
//! over a bar behind them).

#[path = "../../clarisworks/tests/support/mod.rs"]
mod support;

use clarisworks::{parse, Encoding};
use clarisworks_render::build_pages;
use clarisworks_render::model::{Rect, RenderItem, ShapeGeometry};
use support::graphics::{graphics_zone, record, RecordSpec};
use support::kind_offset;
use support::layout::{text_zone, FRAME};
use support::styles::{document_start, PageSpec};

#[test]
fn a_text_frame_draws_its_fill_and_border_behind_its_text() {
    let mut bytes = document_start(&PageSpec::letter(5));
    bytes[kind_offset(5)] = 0;
    let mut frame = RecordSpec::zone_link([10.0, 20.0, 40.0, 220.0], 7, 0);
    frame.fill_color = 4; // yellow
    frame.line_width = 2;
    bytes.extend_from_slice(&graphics_zone(5, 1, &[record(5, &frame)]));
    bytes.extend_from_slice(&text_zone(5, 7, FRAME, b"label"));
    let pages = build_pages(&parse(&bytes).unwrap(), Encoding::MacRoman).unwrap();
    let items = &pages[0].items;
    let frame_rect = Rect {
        x: 54.0 + 20.0,
        y: 72.0 + 10.0,
        width: 200.0,
        height: 30.0,
    };
    let backdrop = items
        .iter()
        .position(|item| {
            matches!(item, RenderItem::Shape(s) if s.geometry == ShapeGeometry::Rectangle(frame_rect)
                && s.fill.is_some() && (s.stroke_width - 2.0).abs() < 1e-6)
        })
        .expect("the frame's rectangle");
    let text = items
        .iter()
        .position(|item| matches!(item, RenderItem::TextBlock(_)))
        .expect("the label");
    assert!(backdrop < text, "the fill is drawn first");
}

#[test]
fn a_frame_without_fill_or_line_draws_no_rectangle() {
    let mut bytes = document_start(&PageSpec::letter(5));
    bytes[kind_offset(5)] = 0;
    let mut frame = RecordSpec::zone_link([10.0, 20.0, 40.0, 220.0], 7, 0);
    frame.fill_pattern = 1;
    frame.line_pattern = 1;
    bytes.extend_from_slice(&graphics_zone(5, 1, &[record(5, &frame)]));
    bytes.extend_from_slice(&text_zone(5, 7, FRAME, b"label"));
    let pages = build_pages(&parse(&bytes).unwrap(), Encoding::MacRoman).unwrap();
    assert!(!pages[0]
        .items
        .iter()
        .any(|item| matches!(item, RenderItem::Shape(_))));
}

/// A spreadsheet text box with `fill_color` and a border `line_width` wide: its rectangles.
fn sheet_box(fill_color: u8, line_width: u8) -> Vec<(bool, bool)> {
    let mut bytes = document_start(&PageSpec::letter(5));
    bytes[kind_offset(5)] = 2;
    let mut frame = RecordSpec::zone_link([10.0, 20.0, 40.0, 220.0], 7, 0);
    frame.fill_color = fill_color;
    frame.line_width = line_width;
    bytes.extend_from_slice(&graphics_zone(5, 1, &[record(5, &frame)]));
    bytes.extend_from_slice(&text_zone(5, 7, FRAME, b"label"));
    let pages = build_pages(&parse(&bytes).unwrap(), Encoding::MacRoman).unwrap();
    pages[0]
        .items
        .iter()
        .filter_map(|item| match item {
            RenderItem::Shape(s) if matches!(s.geometry, ShapeGeometry::Rectangle(_)) => {
                Some((s.fill.is_some(), s.stroke.is_some()))
            }
            _ => None,
        })
        .collect()
}

#[test]
fn a_spreadsheet_text_frame_draws_its_border_but_not_a_coloured_fill() {
    // Public `Event Budget` and `Gradebook`: their note boxes print a yellow or blue border
    // around the text; no coloured fill is painted (11 public boxes with a solid coloured
    // fill, none printed).
    assert_eq!(sheet_box(4, 2), [(false, true)]);
    assert_eq!(sheet_box(4, 0), Vec::<(bool, bool)>::new());
}

#[test]
fn a_bordered_spreadsheet_text_frame_paints_its_white_fill() {
    // Public `Gradebook`: `1 G 53 130 303 378 rF` before its instructions, so the cell grid
    // does not show through the box (12 of 12 public boxes with a solid white fill and a
    // border; 7 of 15 without a border, which stay unpainted).
    assert_eq!(sheet_box(0, 2), [(true, true)]);
    assert_eq!(sheet_box(0, 0), Vec::<(bool, bool)>::new());
}
