//! libmwaw's text output gives a title page no header or footer: their
//! text comes where the second page starts, at the body's first page break.

mod support;

use clarisworks::{parse, Encoding, TextSection};
use support::{document, text_frame, TextFrameSpec};

const HEADER: u8 = 0x20;

fn doc_with(body: &'static [u8], title_page: bool) -> String {
    let main = text_frame(&TextFrameSpec::main(6, vec![body]));
    let mut header = TextFrameSpec::main(6, vec![b"Running head\0"]);
    header.zone_id = 5;
    header.text_type = HEADER;
    let mut doc = parse(&document(6, &[main, text_frame(&header)])).unwrap();
    doc.text_frames[0].sections = vec![TextSection {
        position: 0,
        first_page: 0,
        columns: 1,
        has_title_page: title_page,
        continuous_header_footer: true,
        header_footer: [5, 5, 0, 0],
        ..TextSection::default()
    }];
    doc.plain_text(Encoding::MacRoman)
}

#[test]
fn the_header_follows_the_title_page() {
    assert_eq!(
        doc_with(b"Title\rpage\x0bSecond page\0", true),
        "Title\npage\nRunning head\nSecond page"
    );
}

#[test]
fn without_a_title_page_the_header_comes_first() {
    assert_eq!(
        doc_with(b"Title\x0bSecond page\0", false),
        "Running head\nTitle\nSecond page"
    );
}

#[test]
fn without_a_page_break_the_header_comes_after_the_body() {
    assert_eq!(doc_with(b"Only page\0", true), "Only page\nRunning head");
}
