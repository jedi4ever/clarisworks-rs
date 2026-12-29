mod support;

use clarisworks::{parse, GraphicObject, ObjectKind, Point, Rect, Rgb};
use support::graphics::{graphics_zone, group_data, picture_blocks, polygon_block, record, RecordSpec};
use support::pict::pict_v2;
use support::{header, text_frame, TextFrameSpec};

fn drawing(generation: u8, parts: &[Vec<u8>]) -> Vec<u8> {
    let mut out = header(generation, 0, 512);
    for part in parts {
        out.extend_from_slice(part);
    }
    out
}

fn objects(bytes: &[u8]) -> Vec<GraphicObject> {
    let doc = parse(bytes).expect("parse");
    assert_eq!(doc.graphics.len(), 1, "one graphics zone");
    doc.graphics[0].objects.clone()
}

#[test]
fn reads_shape_kinds_bounds_and_order_for_every_generation() {
    for generation in [1u8, 2, 4, 5, 6] {
        let (rect, oval) = if generation == 1 { (5, 7) } else { (3, 5) };
        let records = vec![
            record(generation, &RecordSpec::new(rect, [10.0, 20.0, 110.5, 220.25])),
            record(generation, &RecordSpec::new(oval, [0.0, 0.0, 50.0, 60.0])),
        ];
        let objects = objects(&drawing(generation, &[graphics_zone(generation, 1, &records)]));
        assert_eq!(objects.len(), 2, "generation {generation}");
        assert_eq!(objects[0].kind, ObjectKind::Rectangle);
        assert_eq!(objects[1].kind, ObjectKind::Oval);
        assert_eq!(
            objects[0].bounds,
            Rect {
                left: 20.0,
                top: 10.0,
                right: 220.25,
                bottom: 110.5
            }
        );
        assert_eq!((objects[0].z_order, objects[1].z_order), (0, 1));
    }
}

#[test]
fn reads_line_round_rect_and_arc_data() {
    let mut line = RecordSpec::new(2, [10.0, 0.0, 30.0, 40.0]);
    line.zone_type = 1; // the line runs from bottom-left to top-right
    let mut round = RecordSpec::new(4, [0.0, 0.0, 40.0, 40.0]);
    round.tail = [16u16, 0, 12, 0].iter().flat_map(|v| v.to_be_bytes()).collect();
    let mut arc = RecordSpec::new(6, [0.0, 0.0, 40.0, 40.0]);
    arc.tail = [0u16, 90].iter().flat_map(|v| v.to_be_bytes()).collect();
    let records: Vec<_> = [line, round, arc].iter().map(|s| record(5, s)).collect();
    let objects = objects(&drawing(5, &[graphics_zone(5, 1, &records)]));
    let start = Point { x: 0.0, y: 30.0 };
    let end = Point { x: 40.0, y: 10.0 };
    assert_eq!(objects[0].kind, ObjectKind::Line { start, end });
    assert_eq!(
        objects[1].kind,
        ObjectKind::RoundRect {
            corner_width: 8.0,
            corner_height: 6.0
        }
    );
    assert_eq!(
        objects[2].kind,
        ObjectKind::Arc {
            start_angle: 0,
            sweep_angle: 90
        }
    );
}

#[test]
fn resolves_style_colours_and_patterns() {
    let mut spec = RecordSpec::new(3, [0.0, 0.0, 10.0, 10.0]);
    spec.line_width = 3;
    spec.line_color = 6; // red in the default palette
    spec.fill_color = 16; // #ffffcc
    spec.fill_pattern = 1; // no fill
    let objects = objects(&drawing(5, &[graphics_zone(5, 1, &[record(5, &spec)])]));
    let style = &objects[0].style;
    assert_eq!(style.line_width, 3.0);
    assert_eq!(style.line_color, Some(Rgb { r: 0xdd, g: 0, b: 0 }));
    assert_eq!(
        style.fill_color,
        Some(Rgb {
            r: 0xff,
            g: 0xff,
            b: 0xcc
        })
    );
    assert!(style.has_line() && !style.has_fill());
}

#[test]
fn links_text_frames_and_nested_groups_by_zone_id() {
    let text = {
        let mut spec = TextFrameSpec::main(5, vec![b"box\0"]);
        spec.zone_id = 7;
        spec.text_type = 0x80;
        text_frame(&spec)
    };
    let inner = graphics_zone(5, 3, &[]);
    let records = vec![
        record(5, &RecordSpec::zone_link([0.0, 0.0, 20.0, 50.0], 7, 0)),
        record(5, &RecordSpec::zone_link([0.0, 0.0, 20.0, 50.0], 3, 0)),
    ];
    let bytes = drawing(5, &[graphics_zone(5, 1, &records), inner, text]);
    let doc = parse(&bytes).unwrap();
    let root = doc
        .graphics
        .iter()
        .find(|zone| zone.zone_id == 1)
        .expect("zone 1");
    assert_eq!(
        root.objects[0].kind,
        ObjectKind::TextFrame {
            zone_id: 7,
            link_index: 0
        }
    );
    assert_eq!(root.objects[1].kind, ObjectKind::Group { zone_id: 3 });
}

#[test]
fn reads_polygon_points_and_picture_data_after_the_zone() {
    let pict = pict_v2(30, 20);
    let records = vec![
        record(5, &RecordSpec::new(7, [100.0, 50.0, 120.0, 80.0])),
        record(5, &RecordSpec::new(8, [0.0, 0.0, 20.0, 30.0])),
    ];
    let data = group_data(&[
        polygon_block(&[(0.0, 0.0), (30.0, 20.0)], true),
        picture_blocks(&pict),
    ]);
    let bytes = drawing(5, &[graphics_zone(5, 1, &records), data]);
    let doc = parse(&bytes).unwrap();
    let objects = &doc.graphics[0].objects;
    let ObjectKind::Polygon { points, smooth, .. } = &objects[0].kind else {
        panic!("polygon expected, got {:?}", objects[0].kind);
    };
    assert!(*smooth);
    assert_eq!(points[1].at, Point { x: 80.0, y: 120.0 }, "points are absolute");
    let ObjectKind::Picture {
        data_offset: Some(offset),
    } = objects[1].kind
    else {
        panic!("picture expected");
    };
    assert!(doc.pictures.iter().any(|p| p.offset == offset));
}

#[test]
fn skips_zones_whose_sizes_do_not_add_up() {
    let mut zone = graphics_zone(5, 1, &[record(5, &RecordSpec::new(3, [0.0, 0.0, 1.0, 1.0]))]);
    zone[7] += 1; // one byte more than header + records
    zone.push(0);
    assert_eq!(parse(&drawing(5, &[zone])).unwrap().graphics, vec![]);
}

#[test]
fn never_panics_on_truncated_graphics() {
    let records = vec![
        record(6, &RecordSpec::new(7, [0.0, 0.0, 20.0, 30.0])),
        record(6, &RecordSpec::zone_link([0.0, 0.0, 20.0, 50.0], 2, 0)),
    ];
    let data = group_data(&[polygon_block(&[(1.0, 2.0)], false)]);
    let bytes = drawing(6, &[graphics_zone(6, 1, &records), data]);
    for len in 0..bytes.len() {
        if let Ok(doc) = parse(&bytes[..len]) {
            let _ = doc.layout();
        }
    }
}
