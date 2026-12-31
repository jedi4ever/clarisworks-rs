//! Two-colour patterns become PDF tiling patterns; rotated shapes carry a turn.

use clarisworks_render::model::{
    PageSize, PatternFill, Rect, RenderItem, RenderPage, Rotation, ShapeGeometry, ShapeItem,
};
use clarisworks_render::style::Rgb;
use clarisworks_render::write_pdf;

const RED: Rgb = Rgb {
    red: 0xdd,
    green: 0,
    blue: 0,
};

fn page(fill_pattern: Option<PatternFill>, rotation: Option<Rotation>) -> RenderPage {
    RenderPage {
        size: PageSize {
            width: 612.0,
            height: 792.0,
        },
        items: vec![RenderItem::Shape(ShapeItem {
            geometry: ShapeGeometry::Rectangle(Rect {
                x: 10.0,
                y: 20.0,
                width: 100.0,
                height: 200.0,
            }),
            fill: Some(RED),
            stroke: None,
            stroke_width: 0.0,
            gradient: None,
            fill_pattern,
            stroke_pattern: None,
            rotation,
        })],
        clip: None,
    }
}

/// `PatternType` values of every pattern object, and the page content as text.
fn inspect(pdf: &[u8]) -> (Vec<i64>, String) {
    let doc = lopdf::Document::load_mem(pdf).expect("PDF parses");
    let mut types: Vec<i64> = doc
        .objects
        .values()
        .filter_map(|object| match object {
            lopdf::Object::Stream(s) => s.dict.get(b"PatternType").ok()?.as_i64().ok(),
            lopdf::Object::Dictionary(d) => d.get(b"PatternType").ok()?.as_i64().ok(),
            _ => None,
        })
        .collect();
    types.sort_unstable();
    let page = *doc.get_pages().values().next().expect("one page");
    let content = doc.get_page_content(page);
    (types, String::from_utf8_lossy(&content).into_owned())
}

#[test]
fn a_pattern_fill_is_a_tiling_pattern() {
    let checkerboard = PatternFill {
        rows: [0xaa, 0x55, 0xaa, 0x55, 0xaa, 0x55, 0xaa, 0x55],
        foreground: RED,
        background: Rgb::WHITE,
    };
    let (types, content) = inspect(&write_pdf(&[page(Some(checkerboard), None)]).unwrap());
    assert_eq!(types, vec![1], "one tiling pattern");
    assert!(content.contains("/Pattern cs"), "{content}");
    let (plain, _) = inspect(&write_pdf(&[page(None, None)]).unwrap());
    assert_eq!(plain, Vec::<i64>::new());
}

#[test]
fn a_pattern_fill_lies_on_its_background_colour() {
    // Viewers anti-alias each tile on its own, so the seams between tiles let what lies
    // under the shape show through as a grid (public slide templates' notes over their
    // backgrounds). AppleWorks's pattern is opaque: the background colour is painted first.
    let checkerboard = PatternFill {
        rows: [0xaa, 0x55, 0xaa, 0x55, 0xaa, 0x55, 0xaa, 0x55],
        foreground: RED,
        background: Rgb::WHITE,
    };
    let (_, content) = inspect(&write_pdf(&[page(Some(checkerboard), None)]).unwrap());
    let solid = content.find("1 1 1 rg").expect("the background is filled");
    let pattern = content.find("/Pattern cs").expect("then the pattern");
    assert!(solid < pattern, "{content}");
}

#[test]
#[allow(clippy::cast_precision_loss)] // matrix entries are small numbers
fn a_pattern_starts_at_the_shape_corner() {
    // AppleWorks prints a pattern as an image of the shape's box, its first pixel the
    // pattern's first (synthetic `ds_pat_phase`, ADR 0077): the tile grid starts at x = 10.
    let checkerboard = PatternFill {
        rows: [0xaa, 0x55, 0xaa, 0x55, 0xaa, 0x55, 0xaa, 0x55],
        foreground: RED,
        background: Rgb::WHITE,
    };
    let pdf = write_pdf(&[page(Some(checkerboard), None)]).unwrap();
    let doc = lopdf::Document::load_mem(&pdf).expect("PDF parses");
    let matrix: Vec<f32> = doc
        .objects
        .values()
        .find_map(|object| match object {
            lopdf::Object::Stream(s) if s.dict.get(b"PatternType").is_ok() => {
                s.dict.get(b"Matrix").ok()?.as_array().ok().cloned()
            }
            _ => None,
        })
        .expect("a pattern matrix")
        .iter()
        .filter_map(|v| v.as_float().ok().or_else(|| v.as_i64().ok().map(|i| i as f32)))
        .collect();
    assert_eq!(matrix.len(), 6, "{matrix:?}");
    assert!((matrix[4] - 10.0).abs() < 1e-3, "{matrix:?}");
}

#[test]
fn a_rotated_shape_is_drawn_under_a_rotation_matrix() {
    let (_, turned) = inspect(&write_pdf(&[page(None, Rotation::about(90.0, (60.0, 120.0)))]).unwrap());
    let (_, straight) = inspect(&write_pdf(&[page(None, None)]).unwrap());
    // krilla folds the turn into the page's y flip (`1 0 0 -1 0 792 cm` when straight):
    // a quarter turn about (60, 120) gives `0 1 1 0 -60 612 cm`, up to rounding.
    assert!(straight.contains("1 0 0 -1 0 792 cm"), "{straight}");
    assert!(!turned.contains("1 0 0 -1 0 792 cm"), "{turned}");
    assert!(turned.contains(" 1 1 ") && turned.contains(" 612 cm"), "{turned}");
}
