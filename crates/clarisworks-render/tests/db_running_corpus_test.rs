//! A database's own header and footer on its printed pages (ADR 0068), against AppleWorks
//! 6's prints in the emulator (`words.tsv` baselines). Public corpus (`make corpus`; skipped
//! when absent).

use clarisworks::{parse, Encoding};
use clarisworks_render::build_pages;
use clarisworks_render::model::{RenderItem, RenderPage};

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

/// The baseline of the first line on `page` whose text starts with `start`.
fn baseline(page: &RenderPage, start: &str) -> Option<f32> {
    page.items.iter().find_map(|item| match item {
        RenderItem::TextBlock(block) => block
            .lines
            .iter()
            .find(|line| {
                line.segments
                    .iter()
                    .any(|s| s.text.trim_start().starts_with(start))
            })
            .map(|line| line.baseline),
        _ => None,
    })
}

#[test]
fn records_start_below_the_document_header() {
    let Some(bytes) = corpus_file("dexvert/Dark Side") else {
        return;
    };
    let pages = build_pages(&parse(&bytes).unwrap(), Encoding::MacRoman).unwrap();
    assert_eq!(pages.len(), 4);
    // AppleWorks: the header line on baseline 29, the first record's value on 41, and 49
    // records a page (page 2 opens with "Emergency Deployment").
    let header = baseline(&pages[0], "Name").expect("the header prints");
    assert!((header - 29.0).abs() <= 1.0, "header baseline {header}");
    let first = baseline(&pages[0], "5D6-RA-7").unwrap();
    assert!((first - 41.0).abs() <= 1.0, "first record baseline {first}");
    let next = baseline(&pages[1], "Emergency").unwrap();
    assert!((next - 41.0).abs() <= 1.0, "page 2 opens with {next}");
}

#[test]
fn footers_end_at_the_bottom_margin() {
    for (name, start) in [
        ("dexvert/Sales Report", "1st"),
        (
            "infinite-mac/ClarisWorks Stationery__Names and Addresses",
            "Printed",
        ),
    ] {
        let Some(bytes) = corpus_file(name) else {
            continue;
        };
        let pages = build_pages(&parse(&bytes).unwrap(), Encoding::MacRoman).unwrap();
        let footer = baseline(&pages[0], start).expect("the footer prints");
        assert!((footer - 753.0).abs() <= 1.0, "{name}: footer baseline {footer}");
    }
}

#[test]
fn a_footer_taller_than_the_page_leaves_the_records_the_whole_area() {
    let Some(bytes) = corpus_file("infinite-mac/ClarisWorks Stationery__Names and Addresses") else {
        return;
    };
    let mut doc = parse(&bytes).unwrap();
    let normal = build_pages(&doc, Encoding::MacRoman).unwrap();
    let footer = doc
        .text_frames
        .iter_mut()
        .find(|f| f.position == clarisworks::FramePosition::Footer)
        .expect("a footer");
    footer.stored_columns.first_mut().expect("a stored box").height = 2000;
    let pages = build_pages(&doc, Encoding::MacRoman).unwrap();
    // The records no longer make room for header and footer; the footer falls back to the
    // page's own footer box (baseline 773 instead of AppleWorks's 753).
    assert!(!pages.is_empty() && pages.len() <= normal.len());
    assert_eq!(baseline(&normal[0], "Printed"), Some(753.0));
    assert_eq!(baseline(&pages[0], "Printed"), Some(773.0));
}
