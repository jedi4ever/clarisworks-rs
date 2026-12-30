//! The public files whose text the table-parity work brought to libmwaw's (`make corpus`;
//! skipped when the corpus is absent): checkboxes spelled as libmwaw spells them, picture
//! ids left out, and the AppleWorks error text (`docs/learnings/table-parity.md`).

use clarisworks::{parse, Encoding};
use std::path::PathBuf;

fn corpus() -> PathBuf {
    PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("tests run under cargo")).join("../../corpus")
}

fn squeezed(text: &str) -> String {
    text.split_whitespace().collect()
}

/// Our plain text and libmwaw's, both without whitespace; `None` without the corpus.
fn texts(name: &str) -> Option<(String, String)> {
    let bytes = std::fs::read(corpus().join("files").join(name)).ok();
    let oracle = std::fs::read(corpus().join("oracle").join(format!("{name}.txt"))).ok();
    let (Some(bytes), Some(oracle)) = (bytes, oracle) else {
        eprintln!("skipped: {name} not in the corpus (run make corpus)");
        return None;
    };
    let ours = parse(&bytes).expect("parse").plain_text(Encoding::MacRoman);
    Some((squeezed(&ours), squeezed(&String::from_utf8_lossy(&oracle))))
}

#[test]
fn databases_with_checkboxes_or_pictures_read_as_libmwaw_reads_them() {
    for name in [
        "Contact Database",
        "Job Search Database",
        "Library Loans",
        "Membership Database",
        "Messages",
        "Student Database",
        "Photo Album",
        "Product Brochure",
    ] {
        if let Some((ours, oracle)) = texts(&format!("infinite-mac/ClarisWorks Stationery__{name}")) {
            assert_eq!(ours, oracle, "{name}");
        }
    }
}

#[test]
fn divisions_by_zero_read_as_appleworks_prints_them() {
    let name = "infinite-mac/ClarisWorks Stationery__Financial Statement Analysis";
    if let Some((ours, _)) = texts(name) {
        assert_eq!(ours.matches("3900#DIV/0!").count(), 1);
        assert_eq!(ours.matches("296#DIV/0!").count(), 1);
        assert!(!ours.contains("#ERROR!"));
    }
}
