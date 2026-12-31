use super::outline_slices;
use crate::model::{Rect, ShapeGeometry};

fn rect(x: f32, y: f32, width: f32, height: f32) -> Rect {
    Rect { x, y, width, height }
}

/// The span the slices meeting a line from `top` to `bottom` keep out (`None`: none meets).
fn span(slices: &[Rect], top: f32, bottom: f32) -> Option<(f32, f32)> {
    slices
        .iter()
        .filter(|s| s.y < bottom && s.bottom() > top)
        .map(|s| (s.x, s.right()))
        .reduce(|a, b| (a.0.min(b.0), a.1.max(b.1)))
}

fn assert_near(got: f32, want: f32) {
    assert!((got - want).abs() <= 2.0, "{got} is not near {want}");
}

/// The synthetic `irr_02_oval` (`tools/emulator/wrap_shapes_specs.py`): an oval at x 252-472,
/// y 212-402 on the page with a 1-point pen and a 5-point gutter; AppleWorks 6 starts the
/// text right of it at these x for the Helvetica 12 lines of baseline 213, 225, 249, 285, 309.
#[test]
fn an_oval_keeps_text_out_of_its_outline_grown_by_half_its_pen_and_the_gutter_all_round() {
    let oval = ShapeGeometry::Oval(rect(252.0, 212.0, 220.0, 190.0));
    let slices = outline_slices(&oval, 1.0, 5.0).expect("an oval has an outline");
    for (baseline, right) in [
        (213.0, 415.0),
        (225.0, 436.0),
        (249.0, 461.0),
        (285.0, 476.0),
        (309.0, 477.0),
    ] {
        let (_, to) = span(&slices, baseline - 9.0, baseline + 3.0).expect("the line meets the oval");
        assert_near(to, right);
    }
    // The gutter counts above too: the line of baseline 201 is free, 213 is not.
    assert_eq!(span(&slices, 192.0, 204.0), None);
    // Gutter 15 (`irr_04`): the line of baseline 201 starts right of the oval at 419.
    let wide = outline_slices(&oval, 1.0, 15.0).unwrap();
    assert_near(span(&wide, 192.0, 204.0).unwrap().1, 419.0);
    // Pen 6 (`irr_05`): baseline 213 starts at 420, 309 at 480.
    let thick = outline_slices(&oval, 6.0, 5.0).unwrap();
    assert_near(span(&thick, 204.0, 216.0).unwrap().1, 420.0);
    assert_near(span(&thick, 300.0, 312.0).unwrap().1, 480.0);
}

#[test]
fn a_line_keeps_text_out_of_its_printed_stroke() {
    // `irr_15_line_pen8`: a line from (222, 222) to (492, 472), pen 8: text right of it
    // starts at 249 on the line of baseline 225 and at 262 on baseline 237: the centred
    // square pen AppleWorks prints, a point wider each way from pen 2 on (ADR 0067; the
    // stroke alone gives 247.2 and 260.0, a disc of the whole pen 250.7 and 263.6).
    let line = ShapeGeometry::Line {
        from: (222.0, 222.0),
        to: (492.0, 472.0),
    };
    let slices = outline_slices(&line, 8.0, 5.0).unwrap();
    assert_near(span(&slices, 216.0, 228.0).unwrap().1, 249.0);
    assert_near(span(&slices, 228.0, 240.0).unwrap().1, 262.0);
    // Pen 1 (`irr_14_line`): 240 and 253.
    let thin = outline_slices(&line, 1.0, 5.0).unwrap();
    assert_near(span(&thin, 216.0, 228.0).unwrap().1, 240.0);
    assert_near(span(&thin, 228.0, 240.0).unwrap().1, 253.0);
}

/// `drawing_wrap_specs.py` `ln_v_*`: a vertical line at x 322 from y 172 to 522 with
/// irregular wrap; AppleWorks 6 starts the text right of it at these x on every line (the
/// first word of the right-hand stretch), pens 1, 2, 4, 8 and 12 with gutters 0 and 5.
#[test]
fn a_thick_line_keeps_a_point_more_than_its_stroke_from_pen_2_on() {
    let line = ShapeGeometry::Line {
        from: (322.0, 172.0),
        to: (322.0, 522.0),
    };
    for (pen, gutter, right) in [
        (1.0, 0.0, 322.0),
        (1.0, 5.0, 327.0),
        (2.0, 0.0, 324.0),
        (4.0, 0.0, 325.0),
        (8.0, 0.0, 327.0),
        (8.0, 5.0, 332.0),
        (12.0, 0.0, 329.0),
        (12.0, 5.0, 334.0),
    ] {
        let slices = outline_slices(&line, pen, gutter).unwrap();
        let to = span(&slices, 300.0, 312.0).unwrap().1;
        assert!(
            (to - right).abs() <= 0.5,
            "pen {pen} gutter {gutter}: {to}, AppleWorks {right}"
        );
    }
    // The left edge keeps only half the pen (QuickDraw's pen hangs right of and below its
    // point): the left stretch's last word ends at 316, 313 and 311 for pens 2, 8 and 12 at
    // gutter 5, and a word ending there would not fit left of a symmetric keep-out.
    for (pen, left) in [(2.0, 316.0), (8.0, 313.0), (12.0, 311.0)] {
        let slices = outline_slices(&line, pen, 5.0).unwrap();
        let from = span(&slices, 300.0, 312.0).unwrap().0;
        assert!((from - left).abs() <= 0.5, "pen {pen}: {from}, AppleWorks {left}");
    }
}

#[test]
fn a_rounded_rectangle_and_a_wedge_follow_their_outline_a_rectangle_keeps_its_box() {
    // `irr_11_rounded`: corner radius 20 at x 252-472, y 212-402: baseline 213 starts at 474,
    // the straight side at 477.
    let rounded = ShapeGeometry::RoundRect {
        rect: rect(252.0, 212.0, 220.0, 190.0),
        radius: 20.0,
    };
    let slices = outline_slices(&rounded, 1.0, 5.0).unwrap();
    assert_near(span(&slices, 204.0, 216.0).unwrap().1, 474.0);
    assert_near(span(&slices, 300.0, 312.0).unwrap().1, 477.0);
    // A closed polygon: a triangle of its outline, nothing below its lowest point.
    let triangle = ShapeGeometry::Polyline {
        points: vec![(100.0, 100.0), (200.0, 200.0), (100.0, 200.0)],
        closed: true,
    };
    let slices = outline_slices(&triangle, 0.0, 0.0).unwrap();
    let (from, to) = span(&slices, 149.0, 151.0).unwrap();
    assert_near(from, 100.0);
    assert_near(to, 151.0);
    assert_eq!(span(&slices, 201.0, 210.0), None);
    assert_eq!(
        outline_slices(&ShapeGeometry::Rectangle(rect(0.0, 0.0, 10.0, 10.0)), 1.0, 5.0),
        None
    );
}
