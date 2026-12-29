//! End to end: synthetic ClarisWorks files to pages and to PDF bytes.

#[path = "../../clarisworks/tests/support/mod.rs"]
mod support;

use clarisworks::{parse, Encoding};
use clarisworks_render::model::{RenderItem, RenderPage};
use clarisworks_render::{build_pages, render_pdf};
use support::pict::{embedded, pict_v2};
use support::{document, text_frame, Run, TextFrameSpec};

fn body(text: &[u8], runs: Vec<Run>) -> Vec<u8> {
    let mut chunk = text.to_vec();
    chunk.push(0);
    let spec = TextFrameSpec {
        runs,
        ..TextFrameSpec::main(6, vec![&chunk])
    };
    text_frame(&spec)
}

fn page_text(page: &RenderPage) -> String {
    let mut out = String::new();
    for item in &page.items {
        if let RenderItem::TextBlock(block) = item {
            for line in &block.lines {
                out.extend(line.segments.iter().map(|s| s.text.as_str()));
                out.push('\n');
            }
        }
    }
    out
}

fn pdf_text(pdf: &[u8]) -> (usize, String) {
    let doc = lopdf::Document::load_mem(pdf).expect("PDF parses");
    let pages: Vec<u32> = doc.get_pages().keys().copied().collect();
    let text = doc.extract_text(&pages).expect("text extracts");
    (pages.len(), text)
}

#[test]
fn renders_body_text_with_styles_on_a_letter_page() {
    let bold = Run {
        start: 6,
        font: 0,
        face: 1,
        size: 18,
    };
    let file = document(6, &[body(b"Hello bold world\rSecond paragraph\r", vec![bold])]);
    let doc = parse(&file).unwrap();
    let pages = build_pages(&doc, Encoding::MacRoman).unwrap();
    assert_eq!(pages.len(), 1);
    assert_eq!((pages[0].size.width, pages[0].size.height), (612.0, 792.0));
    assert_eq!(page_text(&pages[0]), "Hello bold world\nSecond paragraph\n");
    let RenderItem::TextBlock(block) = &pages[0].items[0] else {
        panic!("text first")
    };
    let segments = &block.lines[0].segments;
    assert_eq!(segments[1].text, "bold world");
    assert!(segments[1].style.bold && (segments[1].style.size - 18.0).abs() < 0.01);
    assert!((segments[0].x - 72.0).abs() < 0.01, "left margin");

    let (count, text) = pdf_text(&render_pdf(&doc, Encoding::MacRoman).unwrap());
    assert_eq!(count, 1);
    assert!(
        text.contains("Hello") && text.contains("Second paragraph"),
        "{text}"
    );
}

#[test]
fn long_text_and_page_breaks_make_more_pages() {
    let long: Vec<u8> = b"Lorem ipsum dolor sit amet. ".repeat(600);
    let doc = parse(&document(6, &[body(&long, vec![])])).unwrap();
    let pages = build_pages(&doc, Encoding::MacRoman).unwrap();
    assert!(pages.len() >= 3, "{} pages", pages.len());
    let (count, _) = pdf_text(&render_pdf(&doc, Encoding::MacRoman).unwrap());
    assert_eq!(count, pages.len());

    let broken = parse(&document(6, &[body(b"one\x0btwo", vec![])])).unwrap();
    let pages = build_pages(&broken, Encoding::MacRoman).unwrap();
    assert_eq!(pages.len(), 2);
    assert_eq!(page_text(&pages[1]), "two\n");
}

#[test]
fn header_repeats_on_every_page() {
    let header_text = b"Running head\0".to_vec();
    let header = text_frame(&TextFrameSpec {
        zone_id: 5,
        text_type: 0x20,
        ..TextFrameSpec::main(6, vec![&header_text])
    });
    let doc = parse(&document(6, &[body(b"a\x0bb", vec![]), header])).unwrap();
    let pages = build_pages(&doc, Encoding::MacRoman).unwrap();
    assert_eq!(pages.len(), 2);
    for page in &pages {
        assert!(page_text(page).contains("Running head"));
    }
}

#[test]
fn embedded_pictures_flow_after_the_text() {
    let mut file = document(6, &[body(b"Caption", vec![])]);
    file.extend_from_slice(&embedded(&pict_v2(40, 20)));
    let doc = parse(&file).unwrap();
    let pages = build_pages(&doc, Encoding::MacRoman).unwrap();
    let picture = pages[0].items.iter().find_map(|item| match item {
        RenderItem::Image(image) => Some(image.rect),
        RenderItem::Shape(shape) => match shape.geometry {
            clarisworks_render::model::ShapeGeometry::Rectangle(rect) => Some(rect),
            _ => None,
        },
        _ => None,
    });
    let rect = picture.expect("picture placed");
    assert_eq!((rect.width, rect.height), (40.0, 20.0));
    assert!(rect.y > 72.0, "below the caption");
    pdf_text(&render_pdf(&doc, Encoding::MacRoman).unwrap());
}

#[test]
fn text_outside_the_fonts_becomes_a_box_and_the_rest_survives() {
    let doc = parse(&document(6, &[body(b"\x93\xfa\x96\x7b ok", vec![])])).unwrap();
    let pages = build_pages(&doc, Encoding::ShiftJis).unwrap();
    assert_eq!(page_text(&pages[0]), "日本 ok\n");
    let (_, text) = pdf_text(&render_pdf(&doc, Encoding::ShiftJis).unwrap());
    // Both CJK characters are drawn with the .notdef box; a PDF maps that one glyph to no
    // text, so they cannot be searched (ADR 0016). The Latin text around them still can.
    assert!(text.contains("ok") && !text.contains("日本"), "{text}");
}

#[test]
fn empty_and_truncated_documents_still_render() {
    let mut file = document(
        6,
        &[body(
            b"Some text\rmore",
            vec![Run {
                start: 0,
                font: 3,
                face: 2,
                size: 0,
            }],
        )],
    );
    file.extend_from_slice(&embedded(&pict_v2(10, 10)));
    for len in 0..=file.len() {
        if let Ok(doc) = parse(&file[..len]) {
            let pdf = render_pdf(&doc, Encoding::MacRoman).unwrap();
            assert!(pdf.starts_with(b"%PDF-"));
        }
    }
}
