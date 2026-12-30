//! A drawing's header and footer print in the frames stored for them on the master page
//! (ADR 0041). Public `Function Lesson` (`make corpus`; skipped when absent): AppleWorks 6
//! printed its footer line "Page 1" at 711 points from the top, inside the text area.

use clarisworks::{parse, Encoding};
use clarisworks_render::build_pages;
use clarisworks_render::model::RenderItem;

#[test]
fn the_footer_of_a_drawing_sits_in_its_stored_frame() {
    let path =
        std::path::PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("tests run under cargo"))
            .join("../../corpus/files/infinite-mac/ClarisWorks Stationery__Function Lesson");
    let Ok(bytes) = std::fs::read(&path) else {
        eprintln!("skipped: {} not found (run make corpus)", path.display());
        return;
    };
    let pages = build_pages(&parse(&bytes).unwrap(), Encoding::MacRoman).unwrap();
    let baseline = pages[0]
        .items
        .iter()
        .filter_map(|item| match item {
            RenderItem::TextBlock(block) => Some(&block.lines),
            _ => None,
        })
        .flatten()
        .find(|line| line.segments.iter().any(|s| s.text.contains("Page")))
        .map(|line| line.baseline)
        .expect("the footer line");
    // Footer frame: 72 + 634 to 72 + 648 points; AppleWorks' baseline is at 711.
    assert!((706.0..=720.0).contains(&baseline), "baseline {baseline}");
}
