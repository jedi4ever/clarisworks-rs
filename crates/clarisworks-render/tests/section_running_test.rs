//! Headers and footers per page from the body's sections (title pages, section zones).

#[path = "../../clarisworks/tests/support/mod.rs"]
mod support;

use clarisworks::{parse, Document, TextSection};
use clarisworks_render::internals::build::{running_by_page, Running};

fn doc() -> Document {
    use support::{document, text_frame, TextFrameSpec};
    let main = text_frame(&TextFrameSpec::main(6, vec![b"Body\0"]));
    let mut frames = vec![main];
    for (zone, kind) in [(5u16, 0x20u8), (6, 0x20), (7, 0x40)] {
        let mut spec = TextFrameSpec::main(6, vec![b"Running\0"]);
        spec.zone_id = zone;
        spec.text_type = kind;
        frames.push(text_frame(&spec));
    }
    parse(&document(6, &frames)).unwrap()
}

fn section(first_page: i16, title: bool, continuous: bool, ids: [u16; 4]) -> TextSection {
    TextSection {
        first_page,
        columns: 1,
        has_title_page: title,
        continuous_header_footer: continuous,
        header_footer: ids,
        ..TextSection::default()
    }
}

fn zones(pages: &[Running]) -> Vec<(u16, u16)> {
    pages
        .iter()
        .map(|(h, f)| (h.map_or(0, |f| f.zone_id), f.map_or(0, |f| f.zone_id)))
        .collect()
}

#[test]
fn a_title_page_has_no_header_and_sections_switch_headers() {
    let mut doc = doc();
    doc.text_frames[0].sections = vec![
        section(0, true, false, [5, 5, 7, 7]),
        section(2, false, false, [6, 6, 0, 0]),
    ];
    let header = doc.text_frames.iter().find(|f| f.zone_id == 5);
    let pages = running_by_page(&doc, (header, None), 4);
    assert_eq!(zones(&pages), [(0, 0), (5, 7), (6, 0), (6, 0)]);
}

#[test]
fn continuous_sections_keep_the_header_and_zoneless_sections_the_default() {
    let mut doc = doc();
    doc.text_frames[0].sections = vec![
        section(0, false, false, [0; 4]),
        section(1, false, true, [6, 6, 0, 0]),
    ];
    let header = doc.text_frames.iter().find(|f| f.zone_id == 5);
    assert_eq!(zones(&running_by_page(&doc, (header, None), 3)), [(5, 0); 3]);
}

#[test]
fn left_pages_use_the_left_zone() {
    let mut doc = doc();
    doc.text_frames[0].sections = vec![section(0, false, false, [5, 6, 0, 0])];
    assert_eq!(
        zones(&running_by_page(&doc, (None, None), 3)),
        [(5, 0), (6, 0), (5, 0)]
    );
}
