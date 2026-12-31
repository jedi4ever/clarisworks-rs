//! Field value fonts as AppleWorks 6 prints them, on the public corpus (`make corpus`;
//! skipped when absent; ADR 0063). Expected faces come from AppleWorks's own print of
//! `Medical CW2DBase` in the emulator (page 2: `AIDS Info BBS` and `Gardiner` in
//! Helvetica-Bold, `Ben` and `Mr` in Helvetica, all 12 point).

use clarisworks::{parse, Encoding};
use clarisworks_render::build_pages;
use clarisworks_render::model::{RenderItem, TextSegment};
use clarisworks_render::style::FontFamily;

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

fn segments(item: &RenderItem) -> Vec<&TextSegment> {
    let blocks: Vec<_> = match item {
        RenderItem::TextBlock(block) => vec![block],
        RenderItem::Table(table) => table.cells.iter().collect(),
        _ => Vec::new(),
    };
    blocks
        .into_iter()
        .flat_map(|block| &block.lines)
        .flat_map(|line| &line.segments)
        .collect()
}

#[test]
fn a_classic_database_with_styled_values_prints_them_in_helvetica_with_the_carried_face() {
    let Some(bytes) = corpus_file("dexvert/Medical CW2DBase For Mac") else {
        return;
    };
    let pages = build_pages(&parse(&bytes).unwrap(), Encoding::MacRoman).unwrap();
    let all: Vec<&TextSegment> = pages[1].items.iter().flat_map(segments).collect();
    let face = |text: &str| {
        let segment = all
            .iter()
            .find(|s| s.text.trim() == text)
            .unwrap_or_else(|| panic!("{text} on page 2"));
        let style = &segment.style;
        assert_eq!((style.family, style.size), (FontFamily::Sans, 12.0), "{text}");
        style.bold
    };
    assert!(face("AIDS Info BBS"));
    assert!(face("Gardiner"));
    assert!(!face("Ben"));
    assert!(!face("Mr"));
}
