//! Drawings print their page grid (pages across × down), each page a cell of the text
//! area (docs/format/graphics.md, "Drawing pages"; ADR 0041).

mod support;

use clarisworks::{parse, ObjectKind, Rect};
use support::graphics::{graphics_zone, record, RecordSpec};
use support::kind_offset;
use support::styles::{document_start, PageSpec};

/// A generation-5 drawing with a `pages` grid whose zone 1 holds `records`.
/// `PageSpec::letter`: Letter, margins top 72, left 54, bottom 36, right 18, so each
/// page cell is 540 × 684 points.
fn drawing(pages: (u16, u16), records: &[Vec<u8>]) -> Vec<u8> {
    let mut spec = PageSpec::letter(5);
    spec.pages = pages;
    let mut bytes = document_start(&spec);
    bytes[kind_offset(5)] = 0;
    bytes.extend_from_slice(&graphics_zone(5, 1, records));
    bytes
}

fn rect(bounds: [f32; 4]) -> Vec<u8> {
    record(5, &RecordSpec::new(3, bounds))
}

fn rectangles(page: &clarisworks::PageLayout) -> Vec<Rect> {
    page.objects
        .iter()
        .filter(|p| p.object.kind == ObjectKind::Rectangle)
        .map(|p| p.bounds)
        .collect()
}

#[test]
fn every_page_of_the_grid_is_printed_across_then_down() {
    let pages = parse(&drawing((2, 2), &[rect([10.0, 600.0, 20.0, 620.0])]))
        .unwrap()
        .layout();
    assert_eq!(pages.len(), 4, "2 across x 2 down, empty pages included");
    // Right of the first cell (540 wide): the second page, moved back by one cell.
    assert_eq!(rectangles(&pages[0]), Vec::<Rect>::new());
    let expected = Rect {
        left: 54.0 + 60.0,
        top: 72.0 + 10.0,
        right: 54.0 + 80.0,
        bottom: 72.0 + 20.0,
    };
    assert_eq!(rectangles(&pages[1]), vec![expected]);
}

#[test]
fn an_object_goes_to_the_cell_holding_its_centre() {
    // Rows of 684 points: centre 682 is on page 1 although the bottom crosses the break;
    // centre 700 is on page 2 (second row of a 1 x 2 grid).
    let records = [rect([680.0, 10.0, 684.5, 20.0]), rect([690.0, 10.0, 710.0, 20.0])];
    let pages = parse(&drawing((1, 2), &records)).unwrap().layout();
    assert_eq!(pages.len(), 2);
    assert_eq!(rectangles(&pages[0])[0].top, 72.0 + 680.0);
    assert_eq!(rectangles(&pages[1])[0].top, 72.0 + 6.0);
}

#[test]
fn objects_outside_the_grid_go_to_its_nearest_page() {
    // Crop marks just past the last page's edge do not add a page.
    let records = [rect([683.0, 10.0, 690.0, 20.0]), rect([-4.0, -4.0, 0.0, 0.0])];
    let pages = parse(&drawing((1, 1), &records)).unwrap().layout();
    assert_eq!(pages.len(), 1);
    assert_eq!(rectangles(&pages[0]).len(), 2);
}

#[test]
fn the_master_page_prints_once_on_every_page() {
    // Zone 1 holds the master-page placeholder (zone type 0xa) showing zone 2; AppleWorks
    // prints its objects once per page (public slide templates: one footer per page).
    let mut master = RecordSpec::zone_link([0.0, 0.0, 684.0, 540.0], 2, 0);
    master.zone_type = 0xa;
    let mut bytes = drawing((1, 2), &[record(5, &master)]);
    bytes.extend_from_slice(&graphics_zone(5, 2, &[rect([10.0, 10.0, 20.0, 20.0])]));
    let pages = parse(&bytes).unwrap().layout();
    assert_eq!(pages.len(), 2);
    assert_eq!(rectangles(&pages[0]).len(), 1, "page 1 draws the master once");
    assert_eq!(rectangles(&pages[1]).len(), 1);
}
