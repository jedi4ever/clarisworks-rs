//! End to end: QuickTime JPEG pictures (`QTIM` records) to pages, PDF and HTML.

#[path = "../../clarisworks/tests/support/mod.rs"]
mod support;

use clarisworks::{parse, Encoding};
use clarisworks_render::model::RenderItem;
use clarisworks_render::{build_pages, render_pdf, write_html};
use support::quicktime::{qtim_record, tiny_jpeg};
use support::{document, text_frame, TextFrameSpec};

fn document_with_jpeg() -> (Vec<u8>, Vec<u8>) {
    let jpeg = tiny_jpeg(6, 4, 400);
    let spec = TextFrameSpec::main(6, vec![b"Photo"]);
    let mut file = document(6, &[text_frame(&spec)]);
    file.extend_from_slice(&qtim_record(b"JPG ", &jpeg));
    file.extend_from_slice(&[0, 0, 0, 0]);
    (file, jpeg)
}

#[test]
fn qtim_jpegs_are_drawn_with_their_jpeg_bytes() {
    let (file, jpeg) = document_with_jpeg();
    let doc = parse(&file).unwrap();
    let pages = build_pages(&doc, Encoding::MacRoman).unwrap();
    let image = pages[0]
        .items
        .iter()
        .find_map(|item| match item {
            RenderItem::Image(image) => Some(image),
            _ => None,
        })
        .expect("the JPEG is drawn");
    assert_eq!((image.image.width, image.image.height), (6, 4));
    assert_eq!(image.image.jpeg.as_deref(), Some(&jpeg));
    let pdf = render_pdf(&doc, Encoding::MacRoman).unwrap();
    assert!(pdf.windows(10).any(|w| w == b"/DCTDecode"), "JPEG embedded as is");
    assert!(write_html(&pages).contains("src=\"data:image/jpeg;base64,"));
}
