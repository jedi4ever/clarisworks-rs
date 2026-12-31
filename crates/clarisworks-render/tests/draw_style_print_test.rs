//! Documents the emulator's AppleWorks 6 made and printed (`tools/emulator/draw_style_specs.py`,
//! ADR 0077), rendered as AppleWorks's PostScript drew them. Page offsets differ between our
//! paper coordinates and the PostScript's imageable area, so sizes, fractions and hulls are
//! compared, not page positions.

use clarisworks::{parse, Encoding};
use clarisworks_render::build_pages;
use clarisworks_render::model::{RenderItem, ShapeGeometry, ShapeItem};
use std::path::PathBuf;

fn shapes(name: &str) -> Vec<ShapeItem> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/draw-style")
        .join(name);
    let bytes = std::fs::read(path).expect("fixture");
    let pages = build_pages(&parse(&bytes).expect("parses"), Encoding::MacRoman).expect("renders");
    pages[0]
        .items
        .iter()
        .filter_map(|item| match item {
            RenderItem::Shape(shape) => Some(shape.clone()),
            _ => None,
        })
        .collect()
}

/// Width and height of a closed outline's bounding box.
fn hull_size(shape: &ShapeItem) -> Option<(f32, f32)> {
    let ShapeGeometry::Polyline { points, closed: true } = &shape.geometry else {
        return None;
    };
    let (xs, ys): (Vec<f32>, Vec<f32>) = points.iter().copied().unzip();
    let span = |v: &[f32]| {
        v.iter().copied().fold(f32::NEG_INFINITY, f32::max) - v.iter().copied().fold(f32::INFINITY, f32::min)
    };
    Some((span(&xs), span(&ys)))
}

#[test]
fn lines_print_as_the_hull_of_their_square_pen() {
    let sizes: Vec<(f32, f32)> = shapes("ds_lines.cwk").iter().filter_map(hull_size).collect();
    // `203 98 159.5 @c` (pen 3, 100.5 to 300.75): 98 to 301 by 3.
    assert!(sizes.contains(&(203.0, 3.0)), "{sizes:?}");
    // `347 183 -6 6 453 207 6 347 177 @a` (pen 6, (350.25, 180.25) to (450.5, 210.75)).
    assert!(sizes.contains(&(106.0, 36.0)), "{sizes:?}");
}

#[test]
fn quarter_point_frames_print_on_whole_points() {
    // `99.5 119.5 100 50 rS` for the pen-1 rectangle stored at 100.25, 120.25.
    let found = shapes("ds_frac_quarter.cwk");
    let pen1 = found
        .iter()
        .find_map(|s| match s.geometry {
            ShapeGeometry::Rectangle(r) if (s.stroke_width - 1.0).abs() < 1e-3 => Some(r),
            _ => None,
        })
        .expect("the pen-1 rectangle");
    assert_eq!((pen1.x.fract(), pen1.y.fract()), (0.5, 0.5), "{pen1:?}");
    assert_eq!((pen1.width, pen1.height), (100.0, 50.0));
}

#[test]
fn pattern_tiles_start_at_the_framed_corner() {
    // The pattern images start at `95` for the pen-1 frame drawn at `95.5` (`[65 0 0 15 95 119]`).
    let patterned: Vec<ShapeItem> = shapes("ds_pat_phase.cwk")
        .into_iter()
        .filter(|s| s.fill_pattern.is_some())
        .collect();
    assert_eq!(patterned.len(), 6);
    for shape in &patterned {
        let ShapeGeometry::Rectangle(rect) = shape.geometry else {
            panic!("{shape:?}");
        };
        assert_eq!(shape.pattern_origin(), (rect.x - 0.5, rect.y - 0.5));
        assert_eq!(shape.pattern_origin().0.fract(), 0.0);
    }
}

#[test]
fn a_word_processing_text_box_prints_its_yellow_fill() {
    let yellow = shapes("ds_box_wp.cwk").iter().any(|s| {
        s.fill
            .is_some_and(|f| (f.red, f.green, f.blue) == (0xff, 0xff, 0x00))
    });
    assert!(yellow);
}
