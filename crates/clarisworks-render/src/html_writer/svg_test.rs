use super::*;
use crate::model::{PatternFill, Rotation};

const RED: Rgb = Rgb {
    red: 255,
    green: 0,
    blue: 0,
};

fn rect() -> Rect {
    Rect {
        x: 10.0,
        y: 20.0,
        width: 100.0,
        height: 50.0,
    }
}

fn shape(geometry: ShapeGeometry, fill: Option<Rgb>, stroke: Option<Rgb>) -> String {
    shape_element(&ShapeItem {
        geometry,
        fill,
        stroke,
        stroke_width: 1.5,
        gradient: None,
        fill_pattern: None,
        stroke_pattern: None,
        rotation: None,
    })
    .unwrap_or_default()
}

#[test]
fn draws_rectangles_round_rectangles_and_ovals() {
    assert_eq!(
        shape(ShapeGeometry::Rectangle(rect()), Some(RED), None),
        "<rect x=\"10\" y=\"20\" width=\"100\" height=\"50\" fill=\"#ff0000\"/>"
    );
    let round = ShapeGeometry::RoundRect {
        rect: rect(),
        radius: 80.0,
    };
    assert!(shape(round, None, Some(Rgb::BLACK))
        .ends_with(" rx=\"25\" fill=\"none\" stroke=\"#000000\" stroke-width=\"1.5\"/>"));
    assert_eq!(
        shape(ShapeGeometry::Oval(rect()), None, None),
        "<ellipse cx=\"60\" cy=\"45\" rx=\"50\" ry=\"25\" fill=\"none\"/>"
    );
}

#[test]
fn draws_lines_and_polylines() {
    let line = ShapeGeometry::Line {
        from: (1.0, 2.0),
        to: (3.5, 4.0),
    };
    assert!(shape(line.clone(), None, Some(RED)).starts_with("<line x1=\"1\" y1=\"2\" x2=\"3.5\" y2=\"4\""));
    assert!(
        shape(line, None, Some(RED)).contains(" stroke-linecap=\"square\""),
        "QuickDraw's square pen"
    );
    let points = vec![(0.0, 0.0), (10.0, 0.0), (5.0, 8.0)];
    let open = ShapeGeometry::Polyline {
        points: points.clone(),
        closed: false,
    };
    assert!(shape(open, None, Some(RED)).starts_with("<polyline points=\"0,0 10,0 5,8\""));
    let closed = ShapeGeometry::Polyline { points, closed: true };
    assert!(shape(closed, Some(RED), None).starts_with("<polygon "));
    let empty = ShapeGeometry::Polyline {
        points: vec![],
        closed: true,
    };
    assert_eq!(shape(empty, Some(RED), None), "");
}

#[test]
fn negative_sizes_do_not_make_invalid_svg() {
    let odd = Rect {
        width: -5.0,
        height: f32::NAN,
        ..rect()
    };
    let out = shape(ShapeGeometry::Rectangle(odd), None, Some(RED));
    assert!(out.contains("width=\"0\" height=\"0\""), "{out}");
}

#[test]
fn draws_a_table_grid_only_when_asked() {
    let mut table = TableItem {
        rect: rect(),
        column_widths: vec![40.0, 60.0],
        row_heights: vec![20.0],
        cells: vec![],
        clips: vec![],
        grid: true,
    };
    let grid = grid_element(&table).unwrap();
    assert!(
        grid.contains("d=\"M10 20V40M50 20V40M110 20V40M10 20H110M10 40H110\""),
        "{grid}"
    );
    table.grid = false;
    assert_eq!(grid_element(&table), None);
}

#[test]
fn patterned_and_rotated_shapes_point_at_their_pattern_and_turn() {
    let pattern = PatternFill {
        rows: [0xaa, 0x55, 0xaa, 0x55, 0xaa, 0x55, 0xaa, 0x55],
        foreground: RED,
        background: Rgb::WHITE,
    };
    let out = shape_element(&ShapeItem {
        geometry: ShapeGeometry::Rectangle(rect()),
        fill: Some(RED),
        stroke: Some(RED),
        stroke_width: 2.0,
        gradient: None,
        fill_pattern: Some(pattern),
        stroke_pattern: Some(pattern),
        rotation: Rotation::about(90.0, (60.0, 45.0)),
    })
    .unwrap_or_default();
    // The tiles start at the shape's corner less half its 2-point pen (ADR 0077).
    let (id, _) = super::super::svg_pattern::pattern_definition(&pattern, (9.0, 19.0));
    assert!(out.starts_with("<defs><pattern"), "{out}");
    assert!(out.contains(&format!("fill=\"url(#{id})\"")), "{out}");
    assert!(out.contains(&format!("stroke=\"url(#{id})\"")), "{out}");
    assert!(out.ends_with(" transform=\"rotate(-90 60 45)\"/>"), "{out}");
}

#[test]
fn lines_thinner_than_a_pixel_are_drawn_a_pixel_wide_at_any_zoom_as_pdf_viewers_do() {
    assert_eq!(
        stroke_width(1.0 / 64.0),
        " stroke-width=\"1\" vector-effect=\"non-scaling-stroke\""
    );
    assert_eq!(
        stroke_width(0.5),
        " stroke-width=\"1\" vector-effect=\"non-scaling-stroke\""
    );
    assert_eq!(
        stroke_width(f32::NAN),
        " stroke-width=\"1\" vector-effect=\"non-scaling-stroke\""
    );
    assert_eq!(stroke_width(0.75), " stroke-width=\"0.75\"");
    assert_eq!(stroke_width(2.0), " stroke-width=\"2\"");
}

#[test]
fn a_thin_patterned_line_keeps_its_width_and_a_thin_plain_line_gets_a_pixel() {
    let pattern = PatternFill {
        rows: [0xaa, 0x55, 0xaa, 0x55, 0xaa, 0x55, 0xaa, 0x55],
        foreground: Rgb::BLACK,
        background: Rgb::WHITE,
    };
    let mut item = ShapeItem {
        geometry: ShapeGeometry::Rectangle(rect()),
        fill: None,
        stroke: Some(Rgb::BLACK),
        stroke_width: 0.5,
        gradient: None,
        fill_pattern: None,
        stroke_pattern: Some(pattern),
        rotation: None,
    };
    assert!(shape_element(&item).unwrap().ends_with(" stroke-width=\"0.5\"/>"));
    item.stroke_pattern = None;
    assert!(shape_element(&item)
        .unwrap()
        .ends_with(" stroke-width=\"1\" vector-effect=\"non-scaling-stroke\"/>"));
}
