//! Drawn objects below a printed spreadsheet's first page print where their place in the
//! sheet falls, not where the document's page height would split them (AppleWorks 6's print
//! of the public `Event Budget`: its chart, 431 points below A1, prints on page 2 with its
//! title on baseline 229, below the 80-point header and the rows page 1 did not hold).
//! Public corpus, skipped when absent (`make corpus`).

use clarisworks::{parse, Encoding};
use clarisworks_render::build_pages;
use clarisworks_render::model::RenderItem;

#[test]
fn a_chart_below_the_first_page_prints_at_its_place_in_the_sheet() {
    let path =
        std::path::PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("tests run under cargo"))
            .join("../../corpus/files/infinite-mac/ClarisWorks Stationery__Event Budget");
    let Ok(bytes) = std::fs::read(&path) else {
        eprintln!("skipped: {} not found (run make corpus)", path.display());
        return;
    };
    let pages = build_pages(&parse(&bytes).unwrap(), Encoding::MacRoman).unwrap();
    assert_eq!(pages.len(), 2);
    let title = pages[1]
        .items
        .iter()
        .filter_map(|item| match item {
            RenderItem::TextBlock(block) => Some(block),
            _ => None,
        })
        .flat_map(|block| &block.lines)
        .find(|line| line.segments.iter().any(|s| s.text.contains("EXPECTED")))
        .map(|line| line.baseline);
    let baseline = title.expect("the chart title on page 2");
    assert!((baseline - 229.0).abs() < 5.0, "title baseline {baseline}");
}

#[test]
fn pictures_no_object_places_do_not_print_after_the_cells() {
    // Lease vs Purchase: three 18 x 32 pictures follow its chart's record (its series'
    // pictograms); AppleWorks prints the sheet on one page (ADR 0070).
    let path =
        std::path::PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("tests run under cargo"))
            .join("../../corpus/files/infinite-mac/ClarisWorks Stationery__Lease vs Purchase");
    let Ok(bytes) = std::fs::read(&path) else {
        eprintln!("skipped: {} not found (run make corpus)", path.display());
        return;
    };
    let pages = build_pages(&parse(&bytes).unwrap(), Encoding::MacRoman).unwrap();
    assert_eq!(pages.len(), 1);
}
