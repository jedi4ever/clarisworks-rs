mod support;

use clarisworks::{parse, ObjectKind, Rect};
use support::graphics::{graphics_zone, record, RecordSpec};
use support::header;
use support::layout::{text_zone, FRAME};
use support::styles::{document_start, PageSpec};

const DRAWING: u8 = 0;

fn drawing(parts: &[Vec<u8>]) -> Vec<u8> {
    let mut out = header(5, DRAWING, 512);
    for part in parts {
        out.extend_from_slice(part);
    }
    out
}

fn group_link(zone_id: u16, bounds: [f32; 4]) -> Vec<u8> {
    record(5, &RecordSpec::zone_link(bounds, zone_id, 0))
}

#[test]
fn places_group_members_relative_to_the_group_and_the_margins() {
    let main = graphics_zone(5, 1, &[group_link(3, [200.0, 100.0, 300.0, 200.0])]);
    let inner = graphics_zone(5, 3, &[record(5, &RecordSpec::new(3, [20.0, 10.0, 40.0, 30.0]))]);
    let pages = parse(&drawing(&[main, inner])).unwrap().layout();
    assert_eq!(pages.len(), 1);
    let rect = pages[0]
        .objects
        .iter()
        .find(|p| p.object.kind == ObjectKind::Rectangle)
        .unwrap();
    // No page record in this file: US Letter with 36-point margins.
    let expected = Rect {
        left: 36.0 + 110.0,
        top: 36.0 + 220.0,
        right: 36.0 + 130.0,
        bottom: 36.0 + 240.0,
    };
    assert_eq!(rect.bounds, expected);
    assert_eq!((pages[0].width, pages[0].height), (612.0, 792.0));
}

#[test]
fn group_members_are_offset_by_the_group_corner_on_whole_points() {
    // QuickDraw offsets a group by whole points (ADR 0077): a group at 100.75, 200.5 moves
    // its members by 100, 200; the members keep their own fractions.
    let main = graphics_zone(5, 1, &[group_link(3, [200.5, 100.75, 300.0, 200.0])]);
    let inner = graphics_zone(5, 3, &[record(5, &RecordSpec::new(3, [20.25, 10.5, 40.0, 30.0]))]);
    let pages = parse(&drawing(&[main, inner])).unwrap().layout();
    let rect = pages[0]
        .objects
        .iter()
        .find(|p| p.object.kind == ObjectKind::Rectangle)
        .unwrap();
    assert_eq!((rect.bounds.left, rect.bounds.top), (36.0 + 110.5, 36.0 + 220.25));
}

#[test]
fn word_processing_pages_use_the_page_setup_and_place_page_frames() {
    let mut spec = PageSpec::letter(5);
    spec.size = (842, 595);
    let mut bytes = document_start(&spec);
    bytes.extend_from_slice(&text_zone(5, 1, 0, b"body"));
    let shape = RecordSpec::new(3, [10.0, 20.0, 40.0, 120.0]);
    bytes.extend_from_slice(&graphics_zone(
        5,
        2,
        &[record(5, &shape), group_link(7, [50.0, 20.0, 80.0, 120.0])],
    ));
    bytes.extend_from_slice(&text_zone(5, 7, FRAME, b"box"));
    let doc = parse(&bytes).unwrap();
    let pages = doc.layout();
    // `PageSpec::letter` keeps its US Letter print record: AppleWorks prints on that paper,
    // with the A4 DocHeader's margins (ADR 0039).
    assert_eq!((pages[0].width, pages[0].height), (612.0, 792.0));
    let kinds: Vec<_> = pages[0]
        .objects
        .iter()
        .map(|p| (&p.object.kind, p.bounds))
        .collect();
    // Margins of `PageSpec::letter`: top 72, left 54.
    let at = |top: f32, bottom: f32| Rect {
        left: 54.0 + 20.0,
        top: 72.0 + top,
        right: 54.0 + 120.0,
        bottom: 72.0 + bottom,
    };
    assert!(
        kinds.contains(&(&ObjectKind::Rectangle, at(10.0, 40.0))),
        "{kinds:?}"
    );
    let frame = ObjectKind::TextFrame {
        zone_id: 7,
        link_index: 0,
    };
    assert!(kinds.contains(&(&frame, at(50.0, 80.0))), "{kinds:?}");
}

#[test]
fn objects_below_the_first_page_go_to_later_pages() {
    let low = record(5, &RecordSpec::new(5, [800.0, 10.0, 820.0, 30.0]));
    let main = graphics_zone(
        5,
        1,
        &[record(5, &RecordSpec::new(3, [0.0, 0.0, 10.0, 10.0])), low],
    );
    let pages = parse(&drawing(&[main])).unwrap().layout();
    assert_eq!(pages.len(), 2);
    let oval = &pages[1].objects[0];
    assert_eq!(oval.object.kind, ObjectKind::Oval);
    assert_eq!(oval.bounds.top, 800.0 - 720.0 + 36.0);
}
