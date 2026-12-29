//! `render_html` keeps full-resolution pictures; `render_html_with` with `images: FitToFrame` is the
//! viewer's screen rendering (ADR 0018 addendum).

#[path = "../../clarisworks/tests/support/mod.rs"]
mod support;

use clarisworks::{parse, Encoding};
use clarisworks_render::{render_html, render_html_with, HtmlImages, RenderOptions};
use support::pict::{embedded, pict_v2};
use support::{document, text_frame, TextFrameSpec};

#[test]
fn render_html_is_the_original_image_rendering() {
    let spec = TextFrameSpec::main(6, vec![b"Picture"]);
    let mut file = document(6, &[text_frame(&spec)]);
    file.extend_from_slice(&embedded(&pict_v2(40, 20)));
    let doc = parse(&file).unwrap();
    let html = render_html(&doc, Encoding::MacRoman).unwrap();
    let original = render_html_with(&doc, Encoding::MacRoman, &with_images(HtmlImages::Original)).unwrap();
    assert_eq!(original, html);
    let screen = render_html_with(&doc, Encoding::MacRoman, &with_images(HtmlImages::FitToFrame)).unwrap();
    assert!(screen.contains("<section class=\"page\""));
}

fn with_images(images: HtmlImages) -> RenderOptions {
    RenderOptions {
        images,
        ..RenderOptions::default()
    }
}
