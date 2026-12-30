use super::*;
use crate::model::{ImageItem, Rect, RgbaImage, ShapeGeometry, ShapeItem, TableItem, TextBlock};
use crate::model::{TextLine, TextSegment};
use crate::style::{Rgb, TextStyle};

fn letter(items: Vec<RenderItem>) -> RenderPage {
    RenderPage {
        size: PageSize {
            width: 612.0,
            height: 792.0,
        },
        items,
    }
}

fn block(text: &str, baseline: f32) -> TextBlock {
    TextBlock {
        rect: Rect::default(),
        lines: vec![TextLine {
            baseline,
            segments: vec![TextSegment {
                x: 72.0,
                width: 30.0,
                text: text.into(),
                style: TextStyle::default(),
                inline: None,
                field: None,
            }],
        }],
        rotation: None,
    }
}

fn square(x: f32) -> RenderItem {
    RenderItem::Shape(ShapeItem {
        geometry: ShapeGeometry::Rectangle(Rect {
            x,
            y: 10.0,
            width: 5.0,
            height: 5.0,
        }),
        fill: Some(Rgb::BLACK),
        stroke: None,
        stroke_width: 1.0,
        gradient: None,
        fill_pattern: None,
        stroke_pattern: None,
        rotation: None,
    })
}

#[test]
fn writes_a_self_contained_document_with_one_box_per_page() {
    let html = write_html(&[letter(vec![]), letter(vec![])]);
    assert!(html.starts_with("<!DOCTYPE html>"));
    assert!(html.contains(HTML_CONTENT_SECURITY_POLICY));
    assert_eq!(html.matches("<section class=\"page\"").count(), 2);
    assert!(html.contains("aria-label=\"Page 2\" style=\"width:612pt;height:792pt\""));
    for forbidden in ["<script", "<link", "http:", "https:", "@import", "url("] {
        assert!(!html.contains(forbidden), "{forbidden}");
    }
}

#[test]
fn escapes_the_title() {
    let html = write_html_titled(&[], "</title><script>x</script>");
    assert!(html.contains("<title>&lt;/title&gt;&lt;script&gt;x&lt;/script&gt;</title>"));
}

#[test]
fn keeps_painting_order_and_groups_consecutive_shapes() {
    let page = letter(vec![
        square(1.0),
        square(2.0),
        RenderItem::TextBlock(block("over", 40.0)),
        square(3.0),
    ]);
    let html = write_html(&[page]);
    assert_eq!(html.matches("<svg").count(), 2, "{html}");
    let first_svg = html.find("<svg").unwrap();
    let text = html.find(">over<").unwrap();
    let last_rect = html.rfind("<rect x=\"3\"").unwrap();
    assert!(first_svg < text && text < last_rect);
}

#[test]
fn writes_images_and_tables() {
    let image = RenderItem::Image(ImageItem {
        rect: Rect {
            x: 100.0,
            y: 200.0,
            width: 50.0,
            height: 25.0,
        },
        image: RgbaImage {
            width: 1,
            height: 1,
            pixels: vec![0, 0, 0, 255],
            jpeg: None,
            pdf: None,
        },
    });
    let broken = RenderItem::Image(ImageItem {
        rect: Rect::default(),
        image: RgbaImage {
            width: 9,
            height: 9,
            pixels: vec![],
            jpeg: None,
            pdf: None,
        },
    });
    let table = RenderItem::Table(TableItem {
        rect: Rect::default(),
        column_widths: vec![10.0],
        row_heights: vec![10.0],
        cells: vec![block("A1", 8.0)],
        clips: vec![],
        grid: true,
    });
    let html = write_html(&[letter(vec![image, broken, table])]);
    assert_eq!(html.matches("<img").count(), 1);
    assert!(html.contains("src=\"data:image/png;base64,"));
    assert!(html.contains("style=\"left:100pt;top:200pt;width:50pt;height:25pt\""));
    assert!(html.contains("<div class=\"tbl\"><svg"));
    assert!(html.contains("<div class=\"cell\"><span"));
    assert!(html.contains(">A1</span>"));
}

#[test]
fn clipped_cells_sit_in_a_hidden_overflow_box_at_page_coordinates() {
    let table = RenderItem::Table(TableItem {
        rect: Rect::default(),
        column_widths: vec![10.0],
        row_heights: vec![10.0],
        cells: vec![block("A1", 8.0)],
        clips: vec![Rect {
            x: 20.0,
            y: 30.0,
            width: 40.0,
            height: 14.0,
        }],
        grid: false,
    });
    let html = write_html(&[letter(vec![table])]);
    let clip = "<div class=\"clip\" style=\"left:20pt;top:30pt;width:40pt;height:14pt\">\
                <div class=\"cell\" style=\"left:-20pt;top:-30pt\"><span";
    assert!(html.contains(clip), "{html}");
}

fn photo_in(width: f32, height: f32) -> RenderPage {
    // Noise-like pixels, so PNG cannot compress the full-size image away.
    let mut state = 0x2545_f491_u32;
    let pixels = (0..400 * 200 * 4)
        .map(|_| {
            state ^= state << 13;
            state ^= state >> 17;
            state ^= state << 5;
            state.to_be_bytes()[0]
        })
        .collect();
    letter(vec![RenderItem::Image(ImageItem {
        rect: Rect {
            x: 0.0,
            y: 0.0,
            width,
            height,
        },
        image: RgbaImage {
            width: 400,
            height: 200,
            pixels,
            jpeg: None,
            pdf: None,
        },
    })])
}

fn screen(pages: &[RenderPage]) -> String {
    write_html_with(pages, "ClarisWorks document", HtmlImages::FitToFrame)
}

#[test]
fn screen_pictures_are_encoded_at_twice_their_frame_size_at_most() {
    let small_frame = screen(&[photo_in(50.0, 25.0)]).len();
    let large_frame = screen(&[photo_in(400.0, 200.0)]).len();
    assert!(small_frame * 8 < large_frame, "{small_frame} vs {large_frame}");
}

#[test]
fn by_default_pictures_keep_every_pixel() {
    let small_frame = write_html(&[photo_in(50.0, 25.0)]).len();
    let large_frame = write_html(&[photo_in(400.0, 200.0)]).len();
    assert!(
        small_frame.abs_diff(large_frame) < 10,
        "{small_frame} vs {large_frame}"
    );
    assert!(screen(&[photo_in(50.0, 25.0)]).len() * 8 < small_frame);
}
