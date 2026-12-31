//! Text boxes in a spreadsheet (ADR 0075): text a chain of linked boxes cannot hold is not
//! printed (public `Gradebook`: AppleWorks prints its instructions only inside the two boxes;
//! we continued the overflow at the top of a later page, over the cells).

#[path = "../../clarisworks/tests/support/mod.rs"]
mod support;

use clarisworks::{parse, Encoding};
use clarisworks_render::build_pages;
use clarisworks_render::model::RenderItem;
use support::graphics::{graphics_zone, record, RecordSpec};
use support::kind_offset;
use support::layout::{text_zone, FRAME};
use support::styles::{document_start, PageSpec};

const SPREADSHEET: u8 = 2;

#[test]
fn text_a_sheets_linked_boxes_cannot_hold_is_not_printed() {
    let mut bytes = document_start(&PageSpec::letter(5));
    bytes[kind_offset(5)] = SPREADSHEET;
    let frames = [
        record(5, &RecordSpec::zone_link([10.0, 10.0, 30.0, 100.0], 7, 0)),
        record(5, &RecordSpec::zone_link([40.0, 10.0, 60.0, 100.0], 7, 1)),
    ];
    bytes.extend_from_slice(&graphics_zone(5, 1, &frames));
    let text = "word ".repeat(400);
    bytes.extend_from_slice(&text_zone(5, 7, FRAME, text.as_bytes()));
    let pages = build_pages(&parse(&bytes).unwrap(), Encoding::MacRoman).unwrap();
    let text_pages: Vec<usize> = pages
        .iter()
        .enumerate()
        .filter(|(_, page)| page.items.iter().any(|i| matches!(i, RenderItem::TextBlock(_))))
        .map(|(index, _)| index)
        .collect();
    assert_eq!(text_pages, [0], "the boxes' page only");
}
