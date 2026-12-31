//! Text inside QuickDraw pictures printed as text (ADR 0068), against AppleWorks 6's print
//! of public `Family and Friends List` (its notes layout is a picture of text). Public corpus
//! (`make corpus`; skipped when absent).

use clarisworks::{parse, Encoding};
use clarisworks_render::build_pages;
use clarisworks_render::model::{RenderItem, TextSegment};

fn corpus_file(relative: &str) -> Option<Vec<u8>> {
    let path =
        std::path::PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("tests run under cargo"))
            .join("../../corpus/files")
            .join(relative);
    let bytes = std::fs::read(&path).ok();
    if bytes.is_none() {
        eprintln!("skipped: {} not found (run make corpus)", path.display());
    }
    bytes
}

#[test]
fn a_picture_of_text_prints_its_strings_where_appleworks_does() {
    let Some(bytes) = corpus_file("infinite-mac/ClarisWorks Stationery__Family and Friends List") else {
        return;
    };
    let pages = build_pages(&parse(&bytes).unwrap(), Encoding::MacRoman).unwrap();
    let segments: Vec<(f32, &TextSegment)> = pages[0]
        .items
        .iter()
        .filter_map(|item| match item {
            RenderItem::TextBlock(block) => Some(block),
            _ => None,
        })
        .flat_map(|block| block.lines.iter())
        .flat_map(|line| line.segments.iter().map(move |s| (line.baseline, s)))
        .collect();
    let find = |start: &str| segments.iter().find(|(_, s)| s.text.starts_with(start)).copied();
    // AppleWorks: "Notes on this File: " bold at x 75, baseline 85, then "Family and Friends
    // List" bold italic right after it; "This sample file ..." on baseline 107.
    let (baseline, notes) = find("Notes on this File").expect("the title prints as text");
    assert!(
        (notes.x - 75.0).abs() <= 1.5 && (baseline - 85.0).abs() <= 1.5,
        "{} {baseline}",
        notes.x
    );
    assert!(notes.style.bold && !notes.style.italic && (notes.style.size - 9.0).abs() < 0.1);
    let (_, family) = find("Family and Friends List").unwrap();
    assert!(family.style.italic && (family.x - (notes.x + notes.width)).abs() < 0.01);
    let (baseline, _) = find("This sample file").unwrap();
    assert!((baseline - 107.0).abs() <= 1.5, "{baseline}");
    // The rest of the picture (its rounded frames) is drawn as pixels, no longer a grey
    // placeholder: without its text and `FontName` opcodes the raster decoder takes it.
    let image = pages[0].items.iter().find_map(|item| match item {
        RenderItem::Image(image) => Some(image),
        _ => None,
    });
    assert_eq!(image.map(|i| (i.rect.width, i.rect.height)), Some((453.0, 235.0)));
}
