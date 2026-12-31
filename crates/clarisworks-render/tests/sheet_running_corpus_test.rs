//! A spreadsheet's header and footer print inside the text area, as in word processing, and
//! the cells start below the header (AppleWorks 6's prints in the emulator; public corpus,
//! skipped when absent: `make corpus`).

use clarisworks::{parse, Encoding};
use clarisworks_render::{build_pages_with_options, ConversionTime, RenderItem, RenderOptions, RenderPage};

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

fn pages(name: &str) -> Option<Vec<RenderPage>> {
    let bytes = corpus_file(&format!("infinite-mac/ClarisWorks Stationery__{name}"))?;
    let doc = parse(&bytes).unwrap();
    let now = ConversionTime {
        year: 2026,
        month: 12,
        day: 29,
        hour: 20,
        minute: 25,
        second: 0,
    };
    let options = RenderOptions::default().now(now);
    Some(build_pages_with_options(&doc, Encoding::MacRoman, &options).unwrap())
}

/// Baseline and text of each line of the page's text blocks.
fn lines(page: &RenderPage) -> Vec<(f32, String)> {
    page.items
        .iter()
        .filter_map(|item| match item {
            RenderItem::TextBlock(block) => Some(block),
            _ => None,
        })
        .flat_map(|block| &block.lines)
        .map(|line| {
            (
                line.baseline,
                line.segments.iter().map(|s| s.text.as_str()).collect(),
            )
        })
        .collect()
}

#[test]
fn the_header_prints_at_the_text_area_top_and_the_cells_below_it() {
    // Event Budget: 72-point margins, an 80-point header (logo and title), cells from y 152.
    let Some(pages) = pages("Event Budget") else {
        return;
    };
    let title = lines(&pages[0])
        .into_iter()
        .find(|(_, text)| text.contains("BUDGET FOR"))
        .expect("the header's title");
    assert!((title.0 - 133.0).abs() < 3.0, "title baseline {}", title.0);
    let table_top = pages[0].items.iter().find_map(|item| match item {
        RenderItem::Table(table) => Some(table.rect.y),
        _ => None,
    });
    assert_eq!(table_top, Some(152.0));
}

#[test]
fn the_footer_ends_at_the_text_area_bottom_with_the_documents_date_format() {
    // Home Inventory: a 36-point footer above the 36-point bottom margin, its date field
    // printed "December 29, 2026" on baseline 741.
    let Some(pages) = pages("Home Inventory CWK") else {
        return;
    };
    let footer = lines(&pages[1])
        .into_iter()
        .find(|(_, text)| text.contains("Page"))
        .expect("the footer line");
    assert!(footer.1.contains("December 29, 2026"), "{}", footer.1);
    assert!((footer.0 - 741.0).abs() < 2.0, "footer baseline {}", footer.0);
}
