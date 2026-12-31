//! Pictures turned and mirrored at once, pictures whose pixels do not encode, and table
//! cells without a clip rectangle, as one SVG page draws them.

use super::*;
use crate::model::{ImageItem, PageSize, Rect, RgbaImage, TableItem, TextBlock, TextLine, TextSegment};
use crate::shape_paint::Rotation;
use crate::style::TextStyle;

fn rect(x: f32, y: f32, width: f32, height: f32) -> Rect {
    Rect { x, y, width, height }
}

fn svg_of(items: Vec<RenderItem>) -> String {
    let page = RenderPage {
        size: PageSize {
            width: 612.0,
            height: 792.0,
        },
        items,
        clip: None,
    };
    write_svg_page(&page, 1.0, HtmlImages::Original)
}

fn picture(pixels: Vec<u8>, rotation: Option<Rotation>) -> RenderItem {
    RenderItem::Image(ImageItem {
        rect: rect(200.0, 200.0, 10.0, 10.0),
        image: RgbaImage {
            width: 1,
            height: 1,
            pixels,
            jpeg: None,
            pdf: None,
        },
        rotation,
        mirrored: true,
    })
}

#[test]
fn a_turned_mirrored_picture_turns_then_mirrors_in_one_transform() {
    let turn = Rotation::about(90.0, (205.0, 205.0));
    let svg = svg_of(vec![picture(vec![255, 0, 0, 255], turn)]);
    assert!(
        svg.contains(
            " transform=\"rotate(-90 205 205) translate(410 0) scale(-1 1)\" href=\"data:image/png;base64,"
        ),
        "{svg}"
    );
}

#[test]
fn a_picture_whose_pixels_do_not_encode_is_left_out() {
    // One pixel needs four bytes; three cannot be a PNG.
    let svg = svg_of(vec![picture(vec![255, 0, 0], None)]);
    assert!(!svg.contains("<image"), "{svg}");
    assert!(svg.ends_with("</svg>\n") || svg.ends_with("</svg>"), "{svg}");
}

#[test]
fn a_cell_without_a_clip_rectangle_is_drawn_unclipped() {
    let cell = TextBlock {
        rect: rect(100.0, 100.0, 50.0, 20.0),
        lines: vec![TextLine {
            baseline: 112.0,
            segments: vec![TextSegment {
                x: 100.0,
                width: 0.0,
                text: "free".into(),
                style: TextStyle::default(),
                inline: None,
                field: None,
            }],
        }],
        rotation: None,
    };
    let table = TableItem {
        rect: rect(100.0, 100.0, 50.0, 20.0),
        column_widths: vec![50.0],
        row_heights: vec![20.0],
        cells: vec![cell],
        clips: Vec::new(),
        grid: false,
    };
    let svg = svg_of(vec![RenderItem::Table(table)]);
    assert!(svg.contains(">free</text>"), "{svg}");
    assert!(!svg.contains("clip-path"), "{svg}");
}
