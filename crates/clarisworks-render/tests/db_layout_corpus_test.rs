//! Databases printed in their current layout on the public corpus (`make corpus`; skipped
//! when absent). Page counts are AppleWorks 6's own prints in the emulator (ADR 0044).

use clarisworks::{parse, CellAlignment, Encoding, NumberFormat, PartKind};
use clarisworks_render::build_pages;
use clarisworks_render::model::RenderItem;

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

const STATIONERY: &str = "infinite-mac/ClarisWorks Stationery__";

#[test]
fn databases_print_as_many_pages_as_appleworks() {
    for (name, pages) in [
        ("dexvert/Clients Horizons d'Aventures", 20), // header + one body per page (43 pt origin)
        ("dexvert/Medical CW2DBase For Mac", 361),    // 1,083 records, three per page
        ("dexvert/Namen und Adressen-Standard", 14),
        ("dexvert/Sales Report", 1), // sub-summaries per category, grand total
        (
            "infinite-mac/ClarisWorks Scripts__ClarisWorks AppleEvents List",
            20,
        ),
        ("infinite-mac/ClarisWorks Stationery__Making a Presentation", 6), // footer overruns: one per page
        ("infinite-mac/ClarisWorks Stationery__Membership Database", 2),   // 4 records in the record list
        ("infinite-mac/ClarisWorks Stationery__Cash Receipts", 1),         // introduction taller than a page
        ("infinite-mac/ClarisWorks Stationery__Checkbook and Ledger", 1),  // current layout 7
        ("infinite-mac/ClarisWorks Stationery__Asset Management", 3),
    ] {
        let Some(bytes) = corpus_file(name) else {
            continue;
        };
        let doc = parse(&bytes).unwrap();
        assert_eq!(
            build_pages(&doc, Encoding::MacRoman).unwrap().len(),
            pages,
            "{name}"
        );
    }
}

#[test]
fn reads_the_current_layout_the_record_list_and_the_field_formats() {
    let Some(bytes) = corpus_file(&format!("{STATIONERY}Checkbook and Ledger")) else {
        return;
    };
    let db = parse(&bytes).unwrap().main_database().unwrap().clone();
    assert_eq!((db.layouts.len(), db.current_layout), (8, Some(7)));
    let Some(bytes) = corpus_file(&format!("{STATIONERY}Cash Receipts")) else {
        return;
    };
    let db = parse(&bytes).unwrap().main_database().unwrap().clone();
    assert_eq!((db.records.len(), db.record_order.len()), (17, 11));
    let Some(bytes) = corpus_file("dexvert/Clients Horizons d'Aventures") else {
        return;
    };
    let db = parse(&bytes).unwrap().main_database().unwrap().clone();
    let form = &db.layouts[0];
    assert_eq!(
        (form.graphics_zone, form.parts[0].kind, form.parts[0].height),
        (2, PartKind::Header, 179)
    );
    // The spending field prints `$3,190`: currency, no decimals, thousands, centred.
    let spent = db.layout_fields.iter().find(|f| f.field == 5).unwrap();
    let format = spent.format.unwrap();
    assert_eq!(
        (format.number, format.digits, format.thousands),
        (NumberFormat::Currency, 0, true)
    );
    assert_eq!(format.alignment, CellAlignment::Center);
}

#[test]
fn a_report_prints_its_sub_summaries_and_grand_total() {
    let Some(bytes) = corpus_file("dexvert/Sales Report") else {
        return;
    };
    let doc = parse(&bytes).unwrap();
    let pages = build_pages(&doc, Encoding::MacRoman).unwrap();
    let text: Vec<String> = pages[0]
        .items
        .iter()
        .filter_map(|item| match item {
            RenderItem::TextBlock(block) => Some(block),
            _ => None,
        })
        .flat_map(|block| &block.lines)
        .map(|line| line.segments.iter().map(|s| s.text.as_str()).collect())
        .collect();
    assert_eq!(
        text.iter()
            .filter(|line| line.contains("Total for Category"))
            .count(),
        8
    );
    assert!(text.iter().any(|line| line == "$97.80"));
    assert!(text.iter().any(|line| line == "$535.15"));
}
