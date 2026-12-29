use super::*;
use clarisworks::{Gradient, GradientShape, Rgb as CwRgb};

const RED: CwRgb = CwRgb { r: 0xdd, g: 0, b: 0 };
const BLACK: CwRgb = CwRgb { r: 0, g: 0, b: 0 };
const YELLOW: CwRgb = CwRgb {
    r: 0xff,
    g: 0xff,
    b: 0,
};

fn pdf(c: CwRgb) -> Rgb {
    pdf_rgb(c)
}

fn rect() -> Rect {
    Rect {
        x: 10.0,
        y: 20.0,
        width: 100.0,
        height: 200.0,
    }
}

fn linear(angle: i16, focus: f32) -> Gradient {
    Gradient {
        shape: GradientShape::Linear,
        colors: vec![BLACK, RED, YELLOW],
        angle,
        focus,
        centre: [0; 4],
    }
}

fn close(a: (f32, f32), b: (f32, f32)) -> bool {
    (a.0 - b.0).abs() < 1e-3 && (a.1 - b.1).abs() < 1e-3
}

#[test]
fn angle_90_runs_from_the_bottom_up_over_the_focus_share() {
    let fill = gradient_fill(&linear(90, 0.5), rect());
    let GradientGeometry::Linear { from, to } = fill.geometry else {
        panic!("linear expected")
    };
    assert!(
        close(from, (60.0, 220.0)) && close(to, (60.0, 20.0)),
        "{from:?} {to:?}"
    );
    let offsets: Vec<f32> = fill.stops.iter().map(|s| s.0).collect();
    assert_eq!(offsets, vec![0.0, 0.25, 0.5]);
    assert_eq!(fill.stops[0].1, pdf(BLACK));
    assert_eq!(fill.stops[2].1, pdf(YELLOW));
}

#[test]
fn angle_0_runs_left_to_right_and_a_zero_focus_mirrors_around_the_middle() {
    let fill = gradient_fill(&linear(0, 0.0), rect());
    let GradientGeometry::Linear { from, to } = fill.geometry else {
        panic!("linear expected")
    };
    assert!(close(from, (10.0, 120.0)) && close(to, (110.0, 120.0)));
    let colours: Vec<Rgb> = fill.stops.iter().map(|s| s.1).collect();
    assert_eq!(colours, [BLACK, RED, YELLOW, RED, BLACK].map(pdf).to_vec());
}

#[test]
fn rectangular_gradients_spread_from_the_centre_box_with_the_last_colour_inside() {
    let corner = Gradient {
        shape: GradientShape::Rectangular,
        colors: vec![RED, YELLOW],
        angle: 0,
        focus: 0.0,
        centre: [0, 88, 12, 100],
    };
    let fill = gradient_fill(&corner, rect());
    let GradientGeometry::Radial { centre, radius } = fill.geometry else {
        panic!("radial expected")
    };
    assert!(close(centre, (104.0, 32.0)), "{centre:?}");
    let farthest = (94.0f32.powi(2) + 188.0f32.powi(2)).sqrt();
    assert!((radius - farthest).abs() < 1e-2, "{radius}");
    assert_eq!(fill.stops, vec![(0.0, pdf(YELLOW)), (1.0, pdf(RED))]);
}

#[test]
fn the_mean_colour_stands_in_where_gradients_are_not_drawn() {
    let mean = mean_colour(&linear(0, 1.0));
    assert_eq!(
        mean,
        Rgb {
            red: 0x9e,
            green: 0x55,
            blue: 0
        }
    );
}
