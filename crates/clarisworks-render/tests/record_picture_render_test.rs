//! Record pictures (multimedia fields) printed in their field box (`db_field`), on the public
//! stationery database `Product Brochure` (`make corpus`; skipped when it is absent): the
//! current layout decides whether the picture field is on the page.

use clarisworks::{parse, Document, Encoding};
use clarisworks_render::build_pages;
use clarisworks_render::model::RenderItem;

fn brochure() -> Option<Document> {
    let path =
        std::path::PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("tests run under cargo"))
            .join("../../corpus/files/infinite-mac/ClarisWorks Stationery__Product Brochure");
    let Ok(bytes) = std::fs::read(&path) else {
        eprintln!("skipped: {} not found (run make corpus)", path.display());
        return None;
    };
    Some(parse(&bytes).unwrap())
}

/// Image sizes (width, height) on all pages when the layout named `name` is current.
fn pictures_in(mut doc: Document, name: &[u8]) -> Vec<(f32, f32)> {
    let db = &mut doc.databases[0];
    db.current_layout = db.layouts.iter().position(|l| l.name == name);
    assert!(
        db.current_layout.is_some(),
        "layout {}",
        String::from_utf8_lossy(name)
    );
    let pages = build_pages(&doc, Encoding::MacRoman).unwrap();
    pages
        .iter()
        .flat_map(|page| &page.items)
        .filter_map(|item| match item {
            RenderItem::Image(image) => Some((image.rect.width, image.rect.height)),
            _ => None,
        })
        .collect()
}

#[test]
fn the_saved_intro_layout_shows_no_record_picture() {
    let Some(doc) = brochure() else {
        return;
    };
    assert_eq!(doc.databases[0].current_layout, Some(0));
    // Only the introduction text's inline toolbar icons (paint frames, at most 21 points).
    let pictures = pictures_in(doc, b"Intro");
    assert!(
        pictures.iter().all(|(w, h)| *w <= 21.0 && *h <= 21.0),
        "{pictures:?}"
    );
}

#[test]
fn each_record_shows_its_picture_shrunk_to_its_field_box() {
    let Some(doc) = brochure() else {
        return;
    };
    let sizes = pictures_in(doc, b"Data Entry");
    assert_eq!(sizes.len(), 5, "one picture per product: {sizes:?}");
    // Every picture is wider than the 121-point box: all fill its width, heights differ.
    assert!(
        sizes
            .iter()
            .all(|s| (s.0 - sizes[0].0).abs() < 0.01 && s.0 < 121.0),
        "{sizes:?}"
    );
    assert!(
        sizes.iter().any(|s| (s.1 - sizes[0].1).abs() > 1.0),
        "aspect ratios kept: {sizes:?}"
    );
}

#[test]
fn pictures_smaller_than_the_box_keep_their_natural_size() {
    let Some(doc) = brochure() else {
        return;
    };
    let sizes = pictures_in(doc, b"Catalog");
    assert!(
        sizes.contains(&(122.0, 101.0)) && sizes.contains(&(140.0, 107.0)),
        "{sizes:?}"
    );
    assert!(
        sizes.iter().all(|s| s.0 < 150.0),
        "none wider than the box: {sizes:?}"
    );
}
