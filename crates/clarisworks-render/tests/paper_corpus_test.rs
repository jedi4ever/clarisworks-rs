//! Paper from the print record on the public corpus (`make corpus`; skipped when absent).
//! The teacurran `*_5.0v1_win-6.2.9_osx` files store a portrait `DocHeader` and a landscape
//! print record; AppleWorks 6 printed them landscape in the emulator (ADR 0039).

use clarisworks::{parse, Encoding};
use clarisworks_render::build_pages;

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
fn portrait_doc_header_with_a_landscape_record_prints_landscape() {
    for name in [
        "lorem_5.0v1_win-6.2.9_osx.cwk",
        "brownfoxstyle_5.0v1_win-6.2.9_osx.cwk",
    ] {
        let Some(bytes) = corpus_file(&format!("teacurran/{name}")) else {
            continue;
        };
        let doc = parse(&bytes).unwrap();
        let page = doc.page.as_ref().unwrap();
        assert_eq!(
            (page.width_pt, page.height_pt),
            (612.0, 792.0),
            "{name}: stored DocHeader"
        );
        assert_eq!(page.paper_size(), (792.0, 612.0), "{name}: print record");
        let pages = build_pages(&doc, Encoding::MacRoman).unwrap();
        assert_eq!(
            (pages[0].size.width, pages[0].size.height),
            (792.0, 612.0),
            "{name}"
        );
    }
}
