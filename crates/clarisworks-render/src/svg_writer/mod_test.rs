use super::*;
use crate::model::{
    ImageItem, PageSize, Rect, RgbaImage, ShapeGeometry, ShapeItem, TableItem, TextBlock, TextLine,
    TextSegment,
};
use crate::style::{Rgb, TextStyle};

fn rect(x: f32, y: f32, width: f32, height: f32) -> Rect {
    Rect { x, y, width, height }
}

fn page(items: Vec<RenderItem>) -> RenderPage {
    RenderPage {
        size: PageSize {
            width: 612.0,
            height: 792.0,
        },
        items,
        clip: None,
    }
}

fn block(text: &str, width: f32, style: TextStyle) -> TextBlock {
    TextBlock {
        rect: rect(72.0, 72.0, 400.0, 20.0),
        lines: vec![TextLine {
            baseline: 84.0,
            segments: vec![TextSegment {
                x: 72.0,
                width,
                text: text.into(),
                style,
                inline: None,
                field: None,
            }],
        }],
        rotation: None,
    }
}

#[test]
fn a_page_is_a_white_sheet_of_its_size_in_points() {
    let svg = &write_svg(&[page(vec![])])[0];
    assert!(svg.starts_with(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"612pt\" height=\"792pt\" viewBox=\"0 0 612 792\">"
    ));
    assert!(svg.contains("<rect width=\"612\" height=\"792\" fill=\"#ffffff\"/>"));
    assert!(svg.ends_with("</svg>\n"));
}

#[test]
fn a_reduced_page_is_its_sheet_with_the_page_drawn_onto_it() {
    let svg = write_svg_page(&page(vec![]), 0.5, HtmlImages::Original);
    assert!(
        svg.contains("width=\"306pt\" height=\"396pt\" viewBox=\"0 0 612 792\""),
        "{svg}"
    );
}

#[test]
fn text_sits_on_its_baseline_spread_to_its_width_with_pdf_bars() {
    let fonts = crate::text_spread::shared_fonts().expect("fonts");
    let style = TextStyle {
        underline: true,
        bold: true,
        ..TextStyle::default()
    };
    let natural: f32 = "ab"
        .chars()
        .map(|c| fonts.face(&style).char_advance(c) * 12.0)
        .sum();
    let svg = &write_svg(&[page(vec![RenderItem::TextBlock(block(
        "a<b",
        natural + 3.0,
        style,
    ))])])[0];
    assert!(
        svg.contains("<text x=\"72\" y=\"84\" font-family=\"'Liberation Serif',"),
        "{svg}"
    );
    assert!(svg.contains("font-size=\"12\" font-weight=\"bold\""), "{svg}");
    assert!(svg.contains("xml:space=\"preserve\">a&lt;b</text>"), "{svg}");
    assert!(svg.contains(" letter-spacing=\""), "{svg}");
    // Underline: 0.12 em below the baseline, 0.6 pt thick (0.05 em), as wide as the segment.
    assert!(svg.contains("<rect x=\"72\" y=\"85.44\" width=\""), "{svg}");
    assert!(svg.contains("height=\"0.6\" fill=\"#000000\"/>"), "{svg}");
}

#[test]
fn hollow_shadowed_letters_draw_the_shadow_first_then_the_outline() {
    let style = TextStyle {
        shadow: true,
        ..TextStyle::default()
    };
    let svg = &write_svg(&[page(vec![RenderItem::TextBlock(block("S", 0.0, style))])])[0];
    let shadow = svg
        .find("<text x=\"73\" y=\"85\"")
        .unwrap_or_else(|| panic!("shadow in {svg}"));
    let letters = svg.find("fill=\"#ffffff\" stroke=\"#000000\"").expect("outline");
    assert!(shadow < letters, "{svg}");
}

#[test]
fn shapes_tables_and_pictures_are_drawn_and_cut_pages_clipped() {
    let shape = ShapeItem {
        geometry: ShapeGeometry::Rectangle(rect(10.0, 10.0, 50.0, 20.0)),
        fill: Some(Rgb::BLACK),
        stroke: None,
        stroke_width: 1.0,
        gradient: None,
        fill_pattern: None,
        stroke_pattern: None,
        rotation: None,
    };
    let table = TableItem {
        rect: rect(100.0, 100.0, 50.0, 20.0),
        column_widths: vec![50.0],
        row_heights: vec![20.0],
        cells: vec![block("cell", 0.0, TextStyle::default())],
        clips: vec![rect(100.0, 100.0, 50.0, 20.0)],
        grid: true,
    };
    let image = ImageItem {
        rect: rect(200.0, 200.0, 10.0, 10.0),
        image: RgbaImage {
            width: 1,
            height: 1,
            pixels: vec![255, 0, 0, 255],
            jpeg: None,
            pdf: None,
        },
        rotation: None,
        mirrored: true,
    };
    let mut cut = page(vec![
        RenderItem::Shape(shape),
        RenderItem::Table(table),
        RenderItem::Image(image),
    ]);
    cut.clip = Some(rect(0.0, 0.0, 300.0, 300.0));
    let svg = &write_svg(&[cut])[0];
    assert!(
        svg.contains("<clipPath id=\"c1\"><rect x=\"0\" y=\"0\" width=\"300\" height=\"300\"/>"),
        "{svg}"
    );
    assert!(svg.contains("<g clip-path=\"url(#c1)\">"), "{svg}");
    assert!(
        svg.contains("<rect x=\"10\" y=\"10\" width=\"50\" height=\"20\" fill=\"#000000\"/>"),
        "{svg}"
    );
    assert!(
        svg.contains("stroke=\"#808080\" stroke-width=\"1\" vector-effect=\"non-scaling-stroke\"/>"),
        "the grid: {svg}"
    );
    assert!(
        svg.contains("<g clip-path=\"url(#c2)\"><text"),
        "a clipped cell: {svg}"
    );
    assert!(
        svg.contains("transform=\"translate(410 0) scale(-1 1)\" href=\"data:image/png;base64,"),
        "{svg}"
    );
}

#[test]
fn one_page_for_the_screen_shrinks_its_pictures_and_keeps_the_print_scale() {
    let pixels = (0..=250u8)
        .cycle()
        .take(64 * 64)
        .flat_map(|v| [v, 0, 0, 255])
        .collect();
    let image = RgbaImage {
        width: 64,
        height: 64,
        pixels,
        jpeg: None,
        pdf: None,
    };
    let item = RenderItem::Image(ImageItem {
        rect: rect(10.0, 10.0, 8.0, 8.0),
        image,
        rotation: None,
        mirrored: false,
    });
    let one = page(vec![item]);
    let full = write_svg_page(&one, 1.0, HtmlImages::Original);
    let screen = write_svg_page(&one, 0.5, HtmlImages::FitToFrame);
    assert_eq!(full, write_svg(&[one])[0]);
    assert!(screen.len() < full.len(), "{} >= {}", screen.len(), full.len());
    assert!(screen.contains("width=\"306pt\" height=\"396pt\" viewBox=\"0 0 612 792\""));
}
