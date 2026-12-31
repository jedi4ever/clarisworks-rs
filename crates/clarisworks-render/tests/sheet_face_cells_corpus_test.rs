//! Cell text in underlined, outlined or shadowed faces prints on its row: the face makes a
//! word-processing line deeper (ADR 0070) but a cell keeps its one line inside the row
//! AppleWorks stores (public `Balance Sheet`: the underlined `Prepaid Expenses` amounts,
//! twelve 300s and the year's, print above the total row). Public corpus, skipped when
//! absent (`make corpus`).

use clarisworks::{parse, Encoding};
use clarisworks_render::build_pages;
use clarisworks_render::model::RenderItem;

#[test]
fn underlined_amounts_print_in_their_row() {
    let path =
        std::path::PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("tests run under cargo"))
            .join("../../corpus/files/infinite-mac/ClarisWorks Stationery__Balance Sheet");
    let Ok(bytes) = std::fs::read(&path) else {
        eprintln!("skipped: {} not found (run make corpus)", path.display());
        return;
    };
    let pages = build_pages(&parse(&bytes).unwrap(), Encoding::MacRoman).unwrap();
    let texts: Vec<&str> = pages[0]
        .items
        .iter()
        .filter_map(|item| match item {
            RenderItem::Table(table) => Some(&table.cells),
            _ => None,
        })
        .flatten()
        .flat_map(|block| &block.lines)
        .flat_map(|line| &line.segments)
        .map(|segment| segment.text.as_str())
        .collect();
    let amounts = texts.iter().filter(|text| **text == "300").count();
    assert_eq!(
        amounts, 15,
        "Prepaid Expenses' thirteen and two Securities amounts"
    );
}
