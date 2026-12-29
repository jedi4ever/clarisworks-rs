mod support;

use clarisworks::{parse, ObjectKind, Rect};
use support::graphics::{graphics_zone, record, RecordSpec};
use support::header;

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
