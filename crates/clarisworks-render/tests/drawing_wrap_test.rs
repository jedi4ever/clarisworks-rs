//! Text frames and the wrap objects in front of them (ADR 0067, ADR 0069): AppleWorks 6
//! wraps a text frame round an object with wrap set in front of it only when the frame's text
//! zone is linkable (made with Options > Frame Links on, text-type bit 0x04), in any kind of
//! document. Public `Annual Report`, `Newsletter 1`, `Newsletter 3` (linkable chains and lone
//! frames) wrap; plain frames beside them (`Annual Report` zone 6, `Newsletter 1` zone 15,
//! rectangles a script added) and in drawings without linkable frames (`Holiday Letter`,
//! `drawing_wrap_specs.py`) run under the object; word-processing text boxes AppleWorks 6
//! made (`wb_*`, plain) do too, while the body wraps.

#[path = "../../clarisworks/tests/support/mod.rs"]
mod support;

use clarisworks::{parse, Document, Encoding};
use clarisworks_render::build_pages;
use clarisworks_render::model::{Rect, RenderItem, RenderPage, ShapeGeometry};
use support::graphics::{graphics_zone, record, RecordSpec};
use support::kind_offset;
use support::layout::{text_zone, FRAME};
use support::styles::{document_start, PageSpec};

/// A plain frame's text type, and a linkable one's (public files store 0x82 and 0x86).
const PLAIN: u8 = FRAME | 0x02;
const LINKABLE: u8 = FRAME | 0x06;

/// How the document's text frames are set up.
#[derive(Clone, Copy, Debug)]
enum Frames {
    /// Zone 7 in one frame, nothing linked; its text type.
    Lone(u8),
    /// Zone 7 in two linked columns.
    Linked,
    /// Zone 7 plain in one frame, and zone 8 linked through two small frames elsewhere.
    PlainBesideLinked,
}

/// A ClarisWorks 5 document of `kind` (0 drawing, 1 word processing): zone 7's text and, in
/// front of it, a rectangle with regular wrap across the left column.
fn document(kind: u8, frames: Frames) -> Document {
    let mut bytes = document_start(&PageSpec::letter(5));
    bytes[kind_offset(5)] = kind;
    let link = |bounds, zone, index| record(5, &RecordSpec::zone_link(bounds, zone, index));
    let (mut records, zone7) = match frames {
        Frames::Linked => (
            vec![
                link([10.0, 10.0, 400.0, 200.0], 7, 0),
                link([10.0, 220.0, 400.0, 410.0], 7, 1),
            ],
            LINKABLE,
        ),
        Frames::Lone(text_type) => (vec![link([10.0, 10.0, 400.0, 410.0], 7, 0)], text_type),
        Frames::PlainBesideLinked => (
            vec![
                link([10.0, 10.0, 400.0, 410.0], 7, 0),
                link([500.0, 10.0, 520.0, 200.0], 8, 0),
                link([500.0, 220.0, 520.0, 410.0], 8, 1),
            ],
            PLAIN,
        ),
    };
    let mut rectangle = record(5, &RecordSpec::new(3, [60.0, 0.0, 140.0, 210.0]));
    rectangle[1] = 1; // regular wrap
    records.push(rectangle);
    bytes.extend_from_slice(&graphics_zone(5, 1, &records));
    bytes.extend_from_slice(&text_zone(5, 7, zone7, "word ".repeat(400).as_bytes()));
    bytes.extend_from_slice(&text_zone(5, 8, LINKABLE, b"other"));
    parse(&bytes).unwrap()
}

/// The last rectangle drawn: the wrap object (the frames' borders come first).
fn rectangle(page: &RenderPage) -> Rect {
    page.items
        .iter()
        .rev()
        .find_map(|item| match item {
            RenderItem::Shape(shape) => match shape.geometry {
                ShapeGeometry::Rectangle(rect) => Some(rect),
                _ => None,
            },
            _ => None,
        })
        .expect("the rectangle is drawn")
}

/// Text segments on lines whose baseline lies beside `rect`, drawn over it.
fn over(page: &RenderPage, rect: Rect) -> usize {
    page.items
        .iter()
        .filter_map(|item| match item {
            RenderItem::TextBlock(block) => Some(block),
            _ => None,
        })
        .flat_map(|block| &block.lines)
        .filter(|line| line.baseline > rect.y && line.baseline - 9.0 < rect.bottom())
        .flat_map(|line| &line.segments)
        .filter(|segment| segment.x < rect.right() && segment.x + segment.width > rect.x)
        .count()
}

fn text_over_the_rectangle(kind: u8, frames: Frames) -> usize {
    let pages = build_pages(&document(kind, frames), Encoding::MacRoman).unwrap();
    over(&pages[0], rectangle(&pages[0]))
}

#[test]
fn linkable_frames_wrap_round_the_objects_in_front() {
    assert_eq!(text_over_the_rectangle(0, Frames::Linked), 0, "linked columns");
    assert_eq!(
        text_over_the_rectangle(0, Frames::Lone(LINKABLE)),
        0,
        "lone linkable frame"
    );
}

#[test]
fn plain_frames_run_under_the_objects_in_front() {
    assert!(text_over_the_rectangle(0, Frames::Lone(PLAIN)) > 0, "lone frame");
    assert!(
        text_over_the_rectangle(0, Frames::PlainBesideLinked) > 0,
        "beside a chain"
    );
}

#[test]
fn word_processing_text_boxes_follow_the_same_flag() {
    assert!(
        text_over_the_rectangle(1, Frames::Lone(PLAIN)) > 0,
        "plain text box"
    );
    assert_eq!(
        text_over_the_rectangle(1, Frames::Lone(LINKABLE)),
        0,
        "linkable text box"
    );
}
