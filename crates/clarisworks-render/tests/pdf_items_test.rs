//! The PDF writer draws every kind of page item where the model puts it: pages written by
//! `write_pdf` are drawn back to pixels (hayro, 2 pixels per point) and sampled.

mod pdf_raster;

use clarisworks_render::model::{
    ImageItem, PatternFill, Rect, RenderItem, RgbaImage, Rotation, ShapeGeometry, ShapeItem, TableItem,
};
use clarisworks_render::style::{Rgb, TextStyle};
use clarisworks_render::{write_pdf, RenderError};
use pdf_raster::{drawn, is, page, rect, text_block, BLUE, RED};

fn shape(geometry: ShapeGeometry, fill: Option<Rgb>, stroke: Option<Rgb>) -> RenderItem {
    RenderItem::Shape(ShapeItem {
        geometry,
        fill,
        stroke,
        stroke_width: 2.0,
        gradient: None,
        fill_pattern: None,
        stroke_pattern: None,
        rotation: None,
    })
}

#[test]
fn round_rectangles_ovals_polygons_and_lines_fill_their_outline_only() {
    let triangle = ShapeGeometry::Polyline {
        points: vec![(10.0, 60.0), (40.0, 60.0), (10.0, 90.0)],
        closed: true,
    };
    let items = vec![
        shape(
            ShapeGeometry::RoundRect {
                rect: rect(10.0, 10.0, 30.0, 30.0),
                radius: 10.0,
            },
            Some(RED),
            None,
        ),
        shape(
            ShapeGeometry::Oval(rect(50.0, 10.0, 40.0, 30.0)),
            Some(BLUE),
            None,
        ),
        shape(triangle, Some(RED), None),
        shape(
            ShapeGeometry::Line {
                from: (50.0, 60.0),
                to: (90.0, 60.0),
            },
            None,
            Some(BLUE),
        ),
        shape(
            ShapeGeometry::Polyline {
                points: vec![],
                closed: false,
            },
            Some(RED),
            None,
        ),
    ];
    let at = drawn(page(items, None));
    assert!(
        is(RED)(at(25.0, 25.0)) && !is(RED)(at(10.5, 10.5)),
        "round rectangle"
    );
    assert!(is(BLUE)(at(70.0, 25.0)) && at(51.0, 11.0)[3] == 0, "oval");
    assert!(is(RED)(at(15.0, 65.0)) && at(38.0, 88.0)[3] == 0, "triangle");
    assert!(is(BLUE)(at(70.0, 60.0)) && at(70.0, 63.0)[3] == 0, "line");
}

#[test]
fn a_patterned_line_is_drawn_with_its_pattern() {
    let mut item = ShapeItem {
        geometry: ShapeGeometry::Rectangle(rect(20.0, 20.0, 60.0, 60.0)),
        fill: None,
        stroke: Some(RED),
        stroke_width: 6.0,
        gradient: None,
        fill_pattern: None,
        stroke_pattern: None,
        rotation: None,
    };
    item.stroke_pattern = Some(PatternFill {
        rows: [0xff; 8],
        foreground: BLUE,
        background: RED,
    });
    let at = drawn(page(vec![RenderItem::Shape(item)], None));
    assert!(is(BLUE)(at(20.0, 50.0)), "{:?}", at(20.0, 50.0));
    assert_eq!(at(50.0, 50.0)[3], 0, "not filled");
}

#[test]
fn a_page_clip_cuts_items_to_the_part_that_shows() {
    let cover = shape(
        ShapeGeometry::Rectangle(rect(0.0, 0.0, 100.0, 100.0)),
        Some(RED),
        None,
    );
    let at = drawn(page(vec![cover], Some(rect(0.0, 0.0, 50.0, 100.0))));
    assert!(is(RED)(at(25.0, 50.0)));
    assert_eq!(at(75.0, 50.0)[3], 0);
}

#[test]
fn a_table_draws_its_grey_grid_and_clips_each_cell_to_its_rectangle() {
    let table = TableItem {
        rect: rect(10.0, 10.0, 40.0, 20.0),
        column_widths: vec![20.0, 20.0],
        row_heights: vec![10.0, 10.0],
        cells: vec![text_block(
            "MMMMMMMM",
            0.0,
            80.0,
            TextStyle {
                size: 40.0,
                ..TextStyle::default()
            },
        )],
        clips: vec![rect(0.0, 40.0, 50.0, 60.0)],
        grid: true,
    };
    let at = drawn(page(vec![RenderItem::Table(table)], None));
    let grid = at(30.0, 15.0);
    assert!(
        grid[3] > 0 && grid[0] == grid[2] && grid[0] > 60 && grid[0] < 200,
        "{grid:?}"
    );
    let inked = |xs: std::ops::Range<u8>| {
        xs.flat_map(|x| (40..100u8).map(move |y| (x, y)))
            .any(|(x, y)| at(f32::from(x), f32::from(y))[3] > 0)
    };
    assert!(inked(0..49), "text inside the clip");
    assert!(!inked(51..100), "text outside the clip");
}

fn two_pixels() -> RgbaImage {
    RgbaImage {
        width: 2,
        height: 1,
        pixels: vec![255, 0, 0, 255, 0, 0, 255, 255],
        jpeg: None,
        pdf: None,
    }
}

fn image(rect: Rect, rotation: Option<Rotation>, mirrored: bool) -> RenderItem {
    RenderItem::Image(ImageItem {
        rect,
        image: two_pixels(),
        rotation,
        mirrored,
    })
}

#[test]
fn images_are_mirrored_and_turned_inside_their_rectangle() {
    let plain = drawn(page(vec![image(rect(0.0, 0.0, 100.0, 50.0), None, false)], None));
    assert!(is(RED)(plain(20.0, 25.0)) && is(BLUE)(plain(80.0, 25.0)));
    let mirrored = drawn(page(vec![image(rect(0.0, 0.0, 100.0, 50.0), None, true)], None));
    assert!(is(BLUE)(mirrored(20.0, 25.0)) && is(RED)(mirrored(80.0, 25.0)));
    let half_turn = Rotation::about(180.0, (50.0, 25.0));
    let turned = drawn(page(
        vec![image(rect(0.0, 0.0, 100.0, 50.0), half_turn, false)],
        None,
    ));
    assert!(is(BLUE)(turned(20.0, 25.0)) && is(RED)(turned(80.0, 25.0)));
    let empty = drawn(page(vec![image(rect(10.0, 10.0, 0.0, 20.0), None, false)], None));
    assert_eq!(empty(10.0, 15.0)[3], 0);
}

#[test]
fn a_page_without_area_is_an_error() {
    let mut flat = page(vec![], None);
    flat.size.height = 0.0;
    let err = write_pdf(&[flat]).unwrap_err();
    assert!(
        matches!(&err, RenderError::Pdf(m) if m.starts_with("invalid page size")),
        "{err:?}"
    );
}
