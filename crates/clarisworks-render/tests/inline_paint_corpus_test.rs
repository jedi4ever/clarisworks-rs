//! Paint frames shown inline in text: the stationery databases' introduction pages put the
//! toolbar icons (small paintings) in their text, which AppleWorks prints in the lines
//! (emulator prints of `Video Collection`: five icons in the "Several tools" list).
//! Public corpus, skipped when absent (`make corpus`).

use clarisworks::{parse, Encoding};
use clarisworks_render::build_pages;
use clarisworks_render::model::RenderItem;

#[test]
fn inline_paintings_print_in_their_text_lines() {
    let path =
        std::path::PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("tests run under cargo"))
            .join("../../corpus/files/infinite-mac/ClarisWorks Stationery__Video Collection");
    let Ok(bytes) = std::fs::read(&path) else {
        eprintln!("skipped: {} not found (run make corpus)", path.display());
        return;
    };
    let doc = parse(&bytes).unwrap();
    let pages = build_pages(&doc, Encoding::MacRoman).unwrap();
    let icons = pages[0]
        .items
        .iter()
        .filter(|item| matches!(item, RenderItem::Image(image) if image.rect.width < 30.0 && image.rect.height < 30.0))
        .count();
    assert_eq!(icons, 5);
}
