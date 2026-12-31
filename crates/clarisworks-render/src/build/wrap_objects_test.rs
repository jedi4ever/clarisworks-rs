use super::keep_out;
use clarisworks::{
    FillKind, GraphicObject, GraphicStyle, ObjectKind, PlacedObject, Point, Rect as Bounds, Rgb, Wrap,
};

fn style(pen: f32, wrap: Wrap, gutter: u8) -> GraphicStyle {
    let black = Rgb { r: 0, g: 0, b: 0 };
    GraphicStyle {
        line_width: pen,
        line_color_index: 1,
        fill_color_index: 0,
        line_color: Some(black),
        fill_color: Some(black),
        line_pattern: 2,
        fill_pattern: 1,
        fill_kind: FillKind::Pattern,
        wrap,
        wrap_gutter: Some(gutter),
        arrows: (false, false),
    }
}

fn placed(kind: ObjectKind, bounds: Bounds, style: GraphicStyle) -> PlacedObject {
    PlacedObject {
        bounds,
        offset: (0.0, 0.0),
        zone_id: 1,
        object: GraphicObject {
            offset: 0,
            bounds,
            kind,
            z_order: 0,
            page: Some(1),
            style,
            rotation: 0,
            zone_type: 0,
            ordering: 0,
        },
    }
}

/// `drawing_wrap_specs.py` `ln_v_p08_g5_regular` / `ln_d_p08_g5_regular`: a line with regular
/// wrap, pen 8 and gutter 5 keeps text out of its bounds grown sideways by half the pen and
/// the gutter (AppleWorks 6 starts the text at 331 right of a vertical line at 322, and at 501
/// right of a diagonal ending at 492), not by the whole pen as a rectangle's box.
#[test]
fn a_regular_line_keeps_half_its_pen_and_the_gutter() {
    let (from, to) = (Point { x: 322.0, y: 172.0 }, Point { x: 322.0, y: 522.0 });
    let bounds = Bounds {
        left: 322.0,
        top: 172.0,
        right: 322.0,
        bottom: 522.0,
    };
    let line = placed(
        ObjectKind::Line { start: from, end: to },
        bounds,
        style(8.0, Wrap::Regular, 5),
    );
    let boxes = keep_out(&line, false);
    assert_eq!(boxes.len(), 1);
    assert!((boxes[0].right() - 331.0).abs() < 0.01, "{:?}", boxes[0]);
    assert!((boxes[0].x - 313.0).abs() < 0.01, "{:?}", boxes[0]);
    // Above and below the whole pen: the diagonal's lines match AppleWorks's best so (one
    // line of 17 differs, 12 with half the pen).
    assert!((boxes[0].y - 164.0).abs() < 0.01 && (boxes[0].bottom() - 530.0).abs() < 0.01);
    // A rectangle keeps its whole pen (ADR 0061: pen 6 at 6 points).
    let rect = placed(ObjectKind::Rectangle, bounds, style(8.0, Wrap::Regular, 5));
    assert!((keep_out(&rect, false)[0].right() - 335.0).abs() < 0.01);
}

/// Public `Newsletter 1` (ClarisWorks 5): a text frame of 193.5 x 56 points turned 16 degrees
/// with regular wrap, a 6-point pen and a 5-point gutter; AppleWorks 6 prints the column's
/// line of baseline 284 and the one of 440, none between: the turned box (302.5 to 409.7 on
/// the page) grown by pen and gutter above and below too. Unturned (AppleWorks 6 documents,
/// ADR 0064) it keeps the unturned box, the gutter only sideways.
#[test]
fn a_turned_object_keeps_text_out_of_its_turned_box_in_older_files() {
    let bounds = Bounds {
        left: 72.6,
        top: 328.1,
        right: 266.1,
        bottom: 384.1,
    };
    let mut frame = placed(ObjectKind::Rectangle, bounds, style(6.0, Wrap::Regular, 5));
    frame.object.rotation = 16;
    let turned = keep_out(&frame, true)[0];
    assert!(
        (turned.y - 291.5).abs() < 0.5 && (turned.bottom() - 420.7).abs() < 0.5,
        "{turned:?}"
    );
    let flat = keep_out(&frame, false)[0];
    assert!(
        (flat.y - 322.1).abs() < 0.01 && (flat.bottom() - 390.1).abs() < 0.01,
        "{flat:?}"
    );
}
