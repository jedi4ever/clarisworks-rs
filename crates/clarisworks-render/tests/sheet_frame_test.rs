//! Spreadsheet frames inside other documents print the cells they show (public corpus,
//! `make corpus`; skipped when absent). Positions are AppleWorks 6's own prints in the
//! emulator: `Car For Sale Sign` draws its labels in the frame's blue first column,
//! `Business Plan` its Market Segmentation table on page 3.

use clarisworks::{parse, Encoding};
use clarisworks_render::build_pages;
use clarisworks_render::model::{RenderItem, RenderPage, TableItem};
use std::path::PathBuf;

fn stationery(name: &str) -> Option<Vec<RenderPage>> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../corpus/files/infinite-mac")
        .join(format!("ClarisWorks Stationery__{name}"));
    let Ok(bytes) = std::fs::read(&path) else {
        eprintln!("skipped: {} not found (run make corpus)", path.display());
        return None;
    };
    Some(build_pages(&parse(&bytes).unwrap(), Encoding::MacRoman).unwrap())
}

fn tables(page: &RenderPage) -> Vec<&TableItem> {
    page.items
        .iter()
        .filter_map(|item| match item {
            RenderItem::Table(table) => Some(table),
            _ => None,
        })
        .collect()
}

fn cell_texts(table: &TableItem) -> Vec<String> {
    table
        .cells
        .iter()
        .map(|cell| {
            cell.lines
                .iter()
                .flat_map(|l| l.segments.iter().map(|s| s.text.as_str()))
                .collect()
        })
        .collect()
}

#[test]
fn a_drawing_prints_the_cells_its_spreadsheet_frame_shows() {
    let Some(pages) = stationery("Car For Sale Sign") else {
        return;
    };
    let found = tables(&pages[0]);
    assert_eq!(found.len(), 1);
    let table = found[0];
    assert_eq!(
        cell_texts(table),
        ["Make", "Model", "Year", "Price", "Day Phone", "Eve Phone"]
    );
    // Columns A and B (258 + 390) and six 65-point rows fill the 648 × 390 frame.
    assert_eq!(table.column_widths, [258.0, 390.0]);
    assert_eq!(table.row_heights, [65.0; 6]);
    assert!(table.grid, "the sheet shows its cell grid");
    assert!((table.rect.width - 648.0).abs() < 1.0 && (table.rect.height - 390.0).abs() < 1.0);
}

#[test]
fn frames_on_later_pages_print_on_their_page() {
    let Some(pages) = stationery("Business Plan") else {
        return;
    };
    let texts: Vec<String> = tables(&pages[2]).iter().flat_map(|t| cell_texts(t)).collect();
    for word in ["Segment A", "Year 1", "$608.00"] {
        assert!(texts.iter().any(|t| t == word), "{word} in {texts:?}");
    }
    // The frame is 256 points wide: columns A–F (8 + 4 × 60 + 8), nothing cut.
    let table = tables(&pages[2])[0];
    assert!(table.rect.width <= 256.5, "{}", table.rect.width);
}

#[test]
fn a_second_frame_of_one_sheet_goes_on_below_the_first() {
    let Some(pages) = stationery("Olympic Project") else {
        return;
    };
    let found = tables(&pages[2]);
    assert_eq!(found.len(), 2);
    let words = |table| -> Vec<String> {
        cell_texts(table)
            .into_iter()
            .filter(|t| !t.trim().is_empty())
            .collect()
    };
    let (first, second) = (words(found[0]), words(found[1]));
    assert_eq!(first.first().map(String::as_str), Some("Gold"));
    assert!(first.iter().any(|t| t == "Switzerland") && !first.iter().any(|t| t == "Morocco"));
    assert_eq!(second.first().map(String::as_str), Some("Morocco"));
    assert!(second.iter().any(|t| t == "Average"), "{second:?}");
}
