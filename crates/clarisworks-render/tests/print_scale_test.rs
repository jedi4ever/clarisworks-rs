//! Reduce or Enlarge (ADR 0039 addendum): the PDF page is the physical sheet and the page
//! is drawn scaled onto it, as AppleWorks 6 printed the public teacurran `alice_N%` files
//! (`make corpus`; skipped when absent).

use clarisworks::{parse, Encoding};
use clarisworks_render::render_pdf;

fn media_box(pdf: &[u8]) -> Vec<f32> {
    let doc = lopdf::Document::load_mem(pdf).expect("PDF parses");
    let (_, page) = doc.get_pages().into_iter().next().expect("a page");
    let dict = doc.get_dictionary(page).unwrap();
    let values = dict.get(b"MediaBox").unwrap().as_array().unwrap();
    values.iter().map(|v| v.as_float().unwrap()).collect()
}

#[test]
fn a_reduced_page_prints_on_the_physical_sheet() {
    // One file: each is about 30 pages of text (slow in debug builds).
    for (name, sheet) in [("alice_50%_6.2.9_osx.cwk", [612.0, 792.0])] {
        let path =
            std::path::PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("tests run under cargo"))
                .join("../../corpus/files/teacurran")
                .join(name);
        let Ok(bytes) = std::fs::read(&path) else {
            eprintln!("skipped: {} not found (run make corpus)", path.display());
            continue;
        };
        let pdf = render_pdf(&parse(&bytes).unwrap(), Encoding::MacRoman).unwrap();
        let mb = media_box(&pdf);
        assert!(
            (mb[2] - sheet[0]).abs() < 2.0 && (mb[3] - sheet[1]).abs() < 2.0,
            "{name}: {mb:?}"
        );
    }
}
