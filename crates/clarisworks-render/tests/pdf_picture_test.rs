//! A picture that is a PDF document is embedded in the PDF as a vector form `XObject`.

use clarisworks_render::model::{ImageItem, PageSize, Rect, RenderItem, RenderPage, RgbaImage};
use clarisworks_render::write_pdf;
use std::sync::Arc;

/// A one-page PDF with a filled square, written by krilla.
fn square_pdf() -> Vec<u8> {
    let mut document = krilla::Document::new();
    let mut page = document.start_page_with(krilla::page::PageSettings::from_wh(20.0, 10.0).unwrap());
    let mut surface = page.surface();
    let mut path = krilla::geom::PathBuilder::new();
    path.push_rect(krilla::geom::Rect::from_xywh(2.0, 2.0, 6.0, 6.0).unwrap());
    surface.draw_path(&path.finish().unwrap());
    surface.finish();
    page.finish();
    document.finish().unwrap()
}

fn page(pdf: Option<Vec<u8>>) -> RenderPage {
    RenderPage {
        size: PageSize {
            width: 612.0,
            height: 792.0,
        },
        items: vec![RenderItem::Image(ImageItem {
            rect: Rect {
                x: 100.0,
                y: 100.0,
                width: 200.0,
                height: 100.0,
            },
            image: RgbaImage {
                width: 1,
                height: 1,
                pixels: vec![0xe8, 0xe8, 0xe8, 0xff],
                jpeg: None,
                pdf: pdf.map(Arc::new),
            },
            rotation: None,
            mirrored: false,
        })],
        clip: None,
    }
}

/// (form, image) `XObject` counts in a PDF.
fn xobjects(pdf: &[u8]) -> (usize, usize) {
    let doc = lopdf::Document::load_mem(pdf).expect("PDF parses");
    let subtype = |name: &[u8]| {
        doc.objects
            .values()
            .filter(|object| match object {
                lopdf::Object::Stream(s) => {
                    s.dict.get(b"Subtype").and_then(|v| v.as_name()).ok() == Some(name)
                }
                _ => false,
            })
            .count()
    };
    (subtype(b"Form"), subtype(b"Image"))
}

#[test]
fn a_pdf_picture_becomes_a_form_xobject_not_pixels() {
    let (forms, images) = xobjects(&write_pdf(&[page(Some(square_pdf()))]).unwrap());
    assert!(forms >= 1, "the page is embedded as a form");
    assert_eq!(images, 0, "no stand-in pixels");
}

#[test]
fn a_damaged_pdf_falls_back_to_the_stand_in_and_the_output_still_finishes() {
    let mut broken = square_pdf();
    broken.truncate(broken.len() / 3);
    let (_, images) = xobjects(&write_pdf(&[page(Some(broken))]).unwrap());
    let (_, plain) = xobjects(&write_pdf(&[page(None)]).unwrap());
    assert_eq!(plain, 1);
    assert!(images <= 1);
}
