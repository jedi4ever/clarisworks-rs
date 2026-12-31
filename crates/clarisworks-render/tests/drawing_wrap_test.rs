//! Text frames of a drawing and the wrap objects in front of them (ADR 0067): AppleWorks 6
//! wraps a drawing's text frames, lone or linked, round an object with wrap set in front of
//! them only in a document that has linked text frames (public `Annual Report`,
//! `Newsletter 1`, `Newsletter 3`; rectangles a script added in the emulator wrap
//! there too); in drawings without linked frames (`Holiday Letter`, `Business Plan`,
//! `Direct Mail`, and every drawing AppleWorks 6 made in `drawing_wrap_specs.py`) the lines run
//! full width under the object.

#[path = "../../clarisworks/tests/support/mod.rs"]
mod support;

use clarisworks::{parse, Document, Encoding};
use clarisworks_render::build_pages;
use clarisworks_render::model::{Rect, RenderItem, RenderPage, ShapeGeometry};
use support::graphics::{graphics_zone, record, RecordSpec};
use support::kind_offset;
use support::layout::{text_zone, FRAME};
use support::styles::{document_start, PageSpec};

/// How the drawing's text frames are set up.
#[derive(Clone, Copy, Debug)]
enum Frames {
    /// Zone 7 in one frame, nothing linked.
    Lone,
    /// Zone 7 in two linked columns.
    Linked,
    /// Zone 7 in one frame, and zone 8 linked through two small frames elsewhere.
    LoneBesideLinked,
}

/// A ClarisWorks 5 drawing: zone 7's text and, in front of it, a rectangle with regular wrap
/// across the left column.
fn drawing(frames: Frames) -> Document {
    let mut bytes = document_start(&PageSpec::letter(5));
    bytes[kind_offset(5)] = 0;
    let link = |bounds, zone, index| record(5, &RecordSpec::zone_link(bounds, zone, index));
    let mut records = match frames {
        Frames::Linked => vec![
            link([10.0, 10.0, 400.0, 200.0], 7, 0),
            link([10.0, 220.0, 400.0, 410.0], 7, 1),
        ],
        Frames::Lone => vec![link([10.0, 10.0, 400.0, 410.0], 7, 0)],
        Frames::LoneBesideLinked => vec![
            link([10.0, 10.0, 400.0, 410.0], 7, 0),
            link([500.0, 10.0, 520.0, 200.0], 8, 0),
            link([500.0, 220.0, 520.0, 410.0], 8, 1),
        ],
    };
    let mut rectangle = record(5, &RecordSpec::new(3, [60.0, 0.0, 140.0, 210.0]));
    rectangle[1] = 1; // regular wrap
    records.push(rectangle);
    bytes.extend_from_slice(&graphics_zone(5, 1, &records));
    bytes.extend_from_slice(&text_zone(5, 7, FRAME, "word ".repeat(400).as_bytes()));
    bytes.extend_from_slice(&text_zone(5, 8, FRAME, b"other"));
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

fn text_over_the_rectangle(frames: Frames) -> usize {
    let pages = build_pages(&drawing(frames), Encoding::MacRoman).unwrap();
    over(&pages[0], rectangle(&pages[0]))
}

#[test]
fn a_drawing_with_linked_frames_wraps_its_frames_round_the_objects_in_front() {
    assert_eq!(text_over_the_rectangle(Frames::Linked), 0, "linked columns");
    assert_eq!(text_over_the_rectangle(Frames::LoneBesideLinked), 0, "lone frame");
}

#[test]
fn a_drawing_without_linked_frames_runs_its_frame_under_the_objects_in_front() {
    assert!(text_over_the_rectangle(Frames::Lone) > 0);
}
