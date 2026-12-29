//! The bitmap hook: painting documents as images scaled to fit the page.

#[path = "../../clarisworks/tests/support/mod.rs"]
mod support;

use clarisworks::{parse, Encoding};
use clarisworks_render::build_pages;
use clarisworks_render::model::{ImageItem, RenderItem, RenderPage};
use support::bitmap::{bitmap, black_and_white, BitmapSpec};

fn spec(width: u16, height: u16, palette: Vec<[u8; 3]>, pixels: Vec<u8>) -> BitmapSpec {
    BitmapSpec {
        zone_id: 1,
        width,
        height,
        palette,
        pixels,
    }
}

fn grey_ramp() -> Vec<[u8; 3]> {
    (0..=255u8).map(|v| [v, v, v]).collect()
}

fn file(kind: u8, parts: &[Vec<u8>]) -> Vec<u8> {
    let mut out = support::header(6, kind, 512);
    for part in parts {
        out.extend_from_slice(part);
    }
    out
}

fn images(page: &RenderPage) -> Vec<&ImageItem> {
    page.items
        .iter()
        .filter_map(|item| match item {
            RenderItem::Image(image) => Some(image),
            _ => None,
        })
        .collect()
}

#[test]
fn a_painting_shows_its_bitmap_at_natural_size_when_it_fits() {
    let pixels = vec![0b1010_0000, 0, 0b0100_0000, 0b0100_0000, 0, 0];
    let doc = parse(&file(4, &[bitmap(&spec(10, 3, black_and_white(), pixels))])).unwrap();
    let pages = build_pages(&doc, Encoding::MacRoman).unwrap();
    assert_eq!(pages.len(), 1);
    let found = images(&pages[0]);
    assert_eq!(found.len(), 1);
    let image = found[0];
    assert_eq!((image.image.width, image.image.height), (10, 3));
    assert_eq!(image.image.pixels.len(), 10 * 3 * 4);
    assert_eq!(
        (image.rect.x, image.rect.y, image.rect.width, image.rect.height),
        (72.0, 72.0, 10.0, 3.0)
    );
}

#[test]
fn a_large_painting_shrinks_to_the_content_area_keeping_its_shape() {
    let pixels = vec![128u8; 936 * 20];
    let doc = parse(&file(4, &[bitmap(&spec(936, 20, grey_ramp(), pixels))])).unwrap();
    let pages = build_pages(&doc, Encoding::MacRoman).unwrap();
    let image = images(&pages[0])[0];
    assert!((image.rect.width - 468.0).abs() < 0.01, "{:?}", image.rect);
    assert!((image.rect.height - 10.0).abs() < 0.01);
}

#[test]
fn bitmaps_of_other_documents_wait_for_the_graphics_layout() {
    let pixels = vec![0u8; 6];
    let doc = parse(&file(0, &[bitmap(&spec(10, 3, black_and_white(), pixels))])).unwrap();
    assert_eq!(doc.bitmaps.len(), 1);
    let pages = build_pages(&doc, Encoding::MacRoman).unwrap();
    assert!(pages.iter().all(|p| images(p).is_empty()));
}
