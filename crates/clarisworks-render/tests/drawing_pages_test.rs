//! Drawings print every page of their grid (ADR 0041): synthetic, and the public corpus
//! page counts AppleWorks 6 printed in the emulator (`make corpus`; skipped when absent).

#[path = "../../clarisworks/tests/support/mod.rs"]
mod support;

use clarisworks::{parse, Encoding};
use clarisworks_render::build_pages;
use clarisworks_render::model::RenderItem;
use support::graphics::{graphics_zone, record, RecordSpec};
use support::kind_offset;
use support::layout::{text_zone, FRAME};
use support::styles::{document_start, PageSpec};

#[test]
fn empty_pages_of_the_grid_are_written() {
    let mut spec = PageSpec::letter(5);
    spec.pages = (1, 3);
    let mut bytes = document_start(&spec);
    bytes[kind_offset(5)] = 0;
    let shape = RecordSpec::new(3, [10.0, 10.0, 20.0, 20.0]);
    bytes.extend_from_slice(&graphics_zone(5, 1, &[record(5, &shape)]));
    let pages = build_pages(&parse(&bytes).unwrap(), Encoding::MacRoman).unwrap();
    assert_eq!(pages.len(), 3);
    assert!(pages[1].items.is_empty() && pages[2].items.is_empty());
}

#[test]
fn text_a_drawing_frame_cannot_hold_is_not_printed() {
    let mut spec = PageSpec::letter(5);
    spec.pages = (1, 2);
    let mut bytes = document_start(&spec);
    bytes[kind_offset(5)] = 0;
    // Two linked frames of zone 7 on page 1, far too small for the text.
    let frames = [
        record(5, &RecordSpec::zone_link([10.0, 10.0, 30.0, 100.0], 7, 0)),
        record(5, &RecordSpec::zone_link([40.0, 10.0, 60.0, 100.0], 7, 1)),
    ];
    bytes.extend_from_slice(&graphics_zone(5, 1, &frames));
    let text = "word ".repeat(400);
    bytes.extend_from_slice(&text_zone(5, 7, FRAME, text.as_bytes()));
    let pages = build_pages(&parse(&bytes).unwrap(), Encoding::MacRoman).unwrap();
    assert_eq!(pages.len(), 2);
    assert!(
        !pages[1]
            .items
            .iter()
            .any(|item| matches!(item, RenderItem::TextBlock(_))),
        "no overflow on page 2"
    );
}

#[test]
fn public_drawings_print_as_many_pages_as_appleworks() {
    // (file, pages AppleWorks 6 printed): slide templates whose pages show only the master
    // page, a 2-across newsletter, business cards with crop marks past the page edge.
    let cases = [
        ("ClarisWorks Stationery__B&WStyle1", 4),
        ("ClarisWorks Stationery__Classic Slide", 4),
        ("ClarisWorks Stationery__Newsletter 3", 2),
        ("ClarisWorks Stationery__Newsletter 1", 2),
        ("ClarisWorks Stationery__Business Card 1", 1),
        ("ClarisWorks Stationery__Flyer 4", 1),
    ];
    for (name, expected) in cases {
        let path =
            std::path::PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("tests run under cargo"))
                .join("../../corpus/files/infinite-mac")
                .join(name);
        let Ok(bytes) = std::fs::read(&path) else {
            eprintln!("skipped: {} not found (run make corpus)", path.display());
            continue;
        };
        let pages = build_pages(&parse(&bytes).unwrap(), Encoding::MacRoman).unwrap();
        assert_eq!(pages.len(), expected, "{name}");
    }
}

#[test]
fn an_object_over_a_page_edge_prints_on_both_pages_cut_at_the_edge() {
    let mut spec = PageSpec::letter(5);
    spec.pages = (1, 2);
    let mut bytes = document_start(&spec);
    bytes[kind_offset(5)] = 0;
    // A filled rectangle from 650 to 730 points down the canvas: the page is 684 high, so
    // the rectangle belongs to page 2 and its top 34 points print on page 1.
    let mut shape = RecordSpec::new(3, [650.0, 10.0, 730.0, 100.0]);
    shape.fill_pattern = 2;
    bytes.extend_from_slice(&graphics_zone(5, 1, &[record(5, &shape)]));
    let pages = build_pages(&parse(&bytes).unwrap(), Encoding::MacRoman).unwrap();
    assert_eq!(pages.len(), 2);
    let clip = pages[0].clip.expect("drawing pages show their cell");
    assert_eq!(pages[1].clip, Some(clip));
    let shapes = |page: usize| {
        pages[page]
            .items
            .iter()
            .filter(|i| matches!(i, RenderItem::Shape(_)))
            .count()
    };
    assert_eq!((shapes(0), shapes(1)), (1, 1));
}
