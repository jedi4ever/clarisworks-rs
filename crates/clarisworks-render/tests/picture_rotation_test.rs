//! Turned and mirrored pictures (public corpus, `make corpus`; skipped when absent): AppleWorks
//! 6 printed `Garage Sale Sign`'s middle arrow turned up (rotation 90, counter-clockwise) and
//! its left arrow mirrored (record byte 1 = 0x08), and `One-Fold BW`'s glasses upside down
//! (rotation 180 and mirrored). The SVG writer turns text frames and pictures too.

use clarisworks::{parse, Encoding};
use clarisworks_render::model::{ImageItem, RenderItem};
use clarisworks_render::{build_pages, render_svg};
use std::path::PathBuf;

fn stationery(name: &str) -> Option<clarisworks::Document> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../corpus/files/infinite-mac")
        .join(format!("ClarisWorks Stationery__{name}"));
    let Ok(bytes) = std::fs::read(&path) else {
        eprintln!("skipped: {} not found (run make corpus)", path.display());
        return None;
    };
    Some(parse(&bytes).unwrap())
}

fn images(doc: &clarisworks::Document) -> Vec<ImageItem> {
    build_pages(doc, Encoding::MacRoman).unwrap()[0]
        .items
        .iter()
        .filter_map(|item| match item {
            RenderItem::Image(image) => Some(image.clone()),
            _ => None,
        })
        .collect()
}

#[test]
fn pictures_turn_and_mirror_as_appleworks_prints_them() {
    let Some(doc) = stationery("Garage Sale Sign") else {
        return;
    };
    let arrows = images(&doc);
    assert_eq!(arrows.len(), 3);
    let turns: Vec<(Option<f32>, bool)> = arrows
        .iter()
        .map(|image| (image.rotation.map(|r| r.degrees), image.mirrored))
        .collect();
    assert_eq!(turns, [(Some(90.0), false), (None, false), (None, true)]);
    let svg = render_svg(&doc, Encoding::MacRoman).remove(0);
    assert!(svg.contains("rotate(-90 391 316.5)"), "turned arrow in the SVG");
    assert!(svg.contains("scale(-1 1)"), "mirrored arrow in the SVG");
}

#[test]
fn a_picture_turned_half_way_and_mirrored_is_upside_down() {
    let Some(doc) = stationery("One-Fold BW") else {
        return;
    };
    let glasses: Vec<ImageItem> = images(&doc)
        .into_iter()
        .filter(|i| i.rotation.is_some())
        .collect();
    assert_eq!(glasses.len(), 1);
    assert!(glasses[0].mirrored);
    assert!((glasses[0].rotation.unwrap().degrees - 180.0).abs() < f32::EPSILON);
}

#[test]
fn the_svg_writer_turns_text_frames() {
    let Some(doc) = stationery("For Your Information") else {
        return;
    };
    let svg = render_svg(&doc, Encoding::MacRoman).remove(0);
    assert!(
        svg.contains("<g transform=\"rotate(-270 "),
        "the title turned along the edge"
    );
}
