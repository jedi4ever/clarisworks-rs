//! Page-setup hooks: page size, margins and the header/footer boxes from `Document.page`.

#[path = "../../clarisworks/tests/support/mod.rs"]
mod support;

use clarisworks::{parse, Document, Encoding, Frame, Margins, PageSetup, PrintRecord};
use clarisworks_render::build_pages;
use clarisworks_render::internals::build::hooks::{
    header_footer_frames, header_footer_rects, page_geometry, US_LETTER,
};
use support::{document, text_frame, TextFrameSpec};

fn doc_with_page(page: Option<PageSetup>) -> Document {
    let chunk = b"Hello\0".to_vec();
    let body = text_frame(&TextFrameSpec::main(6, vec![&chunk]));
    let mut doc = parse(&document(6, &[body])).unwrap();
    doc.page = page;
    doc
}

fn setup(width: f32, height: f32, margins: [f32; 4]) -> PageSetup {
    let [top, left, bottom, right] = margins;
    PageSetup {
        width_pt: width,
        height_pt: height,
        margins: Margins {
            top,
            left,
            bottom,
            right,
        },
        header_zone: None,
        footer_zone: None,
        pages_across: None,
        pages_down: None,
        print: None,
        margins_again: None,
        date_format: None,
        first_page_number: None,
    }
}

#[test]
fn a5_page_with_its_own_margins() {
    let doc = doc_with_page(Some(setup(420.0, 595.0, [36.0, 50.0, 40.0, 30.0])));
    let page = page_geometry(&doc);
    assert_eq!((page.size.width, page.size.height), (420.0, 595.0));
    assert_eq!(
        (
            page.content.x,
            page.content.y,
            page.content.width,
            page.content.height
        ),
        (50.0, 36.0, 340.0, 519.0)
    );
    let pages = build_pages(&doc, Encoding::MacRoman).unwrap();
    assert_eq!((pages[0].size.width, pages[0].size.height), (420.0, 595.0));
}

#[test]
fn letter_when_there_is_no_or_no_sane_page_setup() {
    let letter = page_geometry(&doc_with_page(None));
    assert_eq!(letter.size, US_LETTER);
    assert_eq!(letter.content.x, 72.0);
    for bad in [
        setup(0.0, 792.0, [72.0; 4]),
        setup(612.0, -5.0, [72.0; 4]),
        setup(612.0, 792.0, [400.0, 72.0, 400.0, 72.0]),
        setup(612.0, 792.0, [72.0, 300.0, 72.0, 312.0]),
        setup(612.0, 792.0, [-1.0, 72.0, 72.0, 72.0]),
        setup(f32::NAN, 792.0, [72.0; 4]),
        setup(612.0, 20_000.0, [72.0; 4]),
    ] {
        assert_eq!(page_geometry(&doc_with_page(Some(bad))), letter);
    }
}

#[test]
fn margins_never_leave_the_printable_area() {
    // A landscape letter page stored with zero margins; the printer prints from 18 pt in
    // (40 pt on the right).
    let mut page = setup(792.0, 612.0, [0.0; 4]);
    page.print = Some(PrintRecord {
        vertical_dpi: 72,
        horizontal_dpi: 72,
        page: Frame {
            top: 0,
            left: 0,
            bottom: 576,
            right: 734,
        },
        paper: Frame {
            top: -18,
            left: -18,
            bottom: 594,
            right: 774,
        },
        sheet: None,
    });
    let geometry = page_geometry(&doc_with_page(Some(page.clone())));
    let c = geometry.content;
    assert_eq!((c.x, c.y, c.right(), c.bottom()), (18.0, 18.0, 752.0, 594.0));
    // A print record for another paper size says nothing about this page.
    page.width_pt = 1224.0;
    let geometry = page_geometry(&doc_with_page(Some(page)));
    assert_eq!(geometry.content.x, 0.0);
}

#[test]
fn a4_document_with_a_letter_print_record_prints_on_letter() {
    // AppleWorks prints on the print record's paper; the text area stays the DocHeader's.
    let mut page = setup(595.0, 842.0, [54.0, 72.0, 72.0, 72.0]);
    let frame = |top, left, bottom, right| Frame {
        top,
        left,
        bottom,
        right,
    };
    page.print = Some(PrintRecord {
        vertical_dpi: 72,
        horizontal_dpi: 72,
        page: frame(0, 0, 770, 576),
        paper: frame(-8, -18, 784, 594),
        sheet: None,
    });
    let doc = doc_with_page(Some(page));
    let geometry = page_geometry(&doc);
    let c = geometry.content;
    assert_eq!((c.x, c.y, c.width, c.height), (72.0, 54.0, 451.0, 716.0));
    let pages = build_pages(&doc, Encoding::MacRoman).unwrap();
    assert_eq!((pages[0].size.width, pages[0].size.height), (612.0, 792.0));
}

#[test]
fn header_and_footer_frames_come_from_the_doc_info_zone_ids() {
    let frame = |zone: u16, text_type: u8, text: &[u8]| {
        let mut chunk = text.to_vec();
        chunk.push(0);
        text_frame(&TextFrameSpec {
            zone_id: zone,
            text_type,
            ..TextFrameSpec::main(6, vec![&chunk])
        })
    };
    let file = document(
        6,
        &[
            frame(1, 0, b"Body"),
            frame(6, 0x20, b"Old head"),
            frame(13, 0x20, b"Real head"),
            frame(14, 0x40, b"Foot"),
        ],
    );
    let mut doc = parse(&file).unwrap();
    let mut page = setup(612.0, 792.0, [72.0; 4]);
    page.header_zone = Some(13);
    page.pages_across = Some(1);
    page.pages_down = Some(1);
    doc.page = Some(page);
    let (header, footer) = header_footer_frames(&doc);
    assert_eq!(header.map(|f| f.zone_id), Some(13));
    assert_eq!(footer.map(|f| f.zone_id), None, "the DocInfo names no footer");
    doc.page = None;
    let (header, footer) = header_footer_frames(&doc);
    assert_eq!(
        (header.map(|f| f.zone_id), footer.map(|f| f.zone_id)),
        (Some(6), Some(14))
    );
}

#[test]
fn header_and_footer_sit_in_the_stored_margins() {
    let doc = doc_with_page(Some(setup(420.0, 595.0, [40.0, 50.0, 60.0, 30.0])));
    let page = page_geometry(&doc);
    let (header, footer) = header_footer_rects(&doc, &page);
    assert_eq!((header.x, header.width), (50.0, 340.0));
    assert!(
        header.y >= 0.0 && (header.bottom() - 40.0).abs() < 0.01,
        "{header:?}"
    );
    assert!(footer.y >= 535.0 && footer.bottom() <= 595.0 + 0.01, "{footer:?}");
}
