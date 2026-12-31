//! Page setup margins: a margin may be negative while the printable area stays positive and
//! no margin goes past minus the paper's size (`docs/format/page-setup.md`). The `LibreOffice`
//! AppleWorks 6 presentation
//! (`impress/ClarisWorks_6.0.cwk`) stores portrait US Letter with margins 156, 30, 156, −58:
//! its 640 × 480 slide runs 58 points past the paper's right edge.

mod support;

use clarisworks::parse;
use support::styles::{document_start, PageSpec};
use support::{text_frame, TextFrameSpec};

fn page_with(size: (u16, u16), margins: [i16; 4]) -> Option<clarisworks::PageSetup> {
    let mut spec = PageSpec::letter(6);
    spec.size = size;
    spec.margins = margins.map(|m| u16::from_be_bytes(m.to_be_bytes()));
    let mut bytes = document_start(&spec);
    bytes.extend_from_slice(&text_frame(&TextFrameSpec::main(6, vec![b"Slide\0"])));
    parse(&bytes).unwrap().page
}

#[test]
fn a_negative_margin_with_a_positive_printable_area_is_kept() {
    let page = page_with((792, 612), [156, 30, 156, -58]).expect("page setup");
    assert_eq!((page.width_pt, page.height_pt), (612.0, 792.0));
    assert_eq!(page.margins.right, -58.0);
    assert_eq!((page.text_width(), page.text_height()), (640.0, 480.0));
}

#[test]
fn margins_leaving_no_printable_area_or_past_the_paper_do_not_validate() {
    assert!(page_with((792, 612), [156, 400, 156, 300]).is_none());
    assert!(page_with((792, 612), [400, 30, 400, 30]).is_none());
    assert!(page_with((792, 612), [156, 30, 156, -700]).is_none());
}
