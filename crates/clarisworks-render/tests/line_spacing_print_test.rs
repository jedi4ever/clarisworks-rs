//! Line spacing against AppleWorks's own prints (ADR 0057): synthetic documents AppleWorks 6
//! made through `AppleScript` (`tools/emulator/guest/spacing-documents.applescript`; synthetic
//! words, single to triple and fixed-point spacing, space before and after, a word twice the
//! size), laid out by us, every baseline compared with the one AppleWorks printed
//! (`fixtures/line-spacing/aw-baselines.tsv`, read off its `PostScript`).

use std::collections::BTreeMap;
use std::path::PathBuf;

use clarisworks::{parse, Encoding};
use clarisworks_render::build_pages;
use clarisworks_render::model::RenderItem;

fn fixtures() -> PathBuf {
    PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("cargo sets the manifest dir"))
        .join("tests/fixtures/line-spacing")
}

/// AppleWorks's baselines per document: (page, baseline) in print order.
fn printed() -> BTreeMap<String, Vec<(usize, f32)>> {
    let text = std::fs::read_to_string(fixtures().join("aw-baselines.tsv")).expect("baselines");
    let mut out: BTreeMap<String, Vec<(usize, f32)>> = BTreeMap::new();
    for line in text.lines().filter(|l| !l.starts_with('#')) {
        let fields: Vec<&str> = line.split('\t').collect();
        let page = fields[1].parse().expect("page");
        let y = fields[2].parse().expect("baseline");
        out.entry(fields[0].to_string()).or_default().push((page, y));
    }
    out
}

/// Our baselines of the body text, (page, baseline) top to bottom.
fn ours(name: &str) -> Vec<(usize, f32)> {
    let bytes = std::fs::read(fixtures().join(format!("{name}.cwk"))).expect("fixture");
    let doc = parse(&bytes).expect("parses");
    let pages = build_pages(&doc, Encoding::MacRoman).expect("renders");
    let mut out = Vec::new();
    for (number, page) in pages.iter().enumerate() {
        for item in &page.items {
            if let RenderItem::TextBlock(block) = item {
                for line in block
                    .lines
                    .iter()
                    .filter(|l| l.segments.iter().any(|s| !s.text.trim().is_empty()))
                {
                    out.push((number + 1, line.baseline));
                }
            }
        }
    }
    out
}

#[test]
fn every_line_sits_on_appleworks_s_baseline() {
    let printed = printed();
    assert_eq!(printed.len(), 4, "four documents");
    for (name, want) in &printed {
        let got = ours(name);
        assert_eq!(got.len(), want.len(), "{name}: line count");
        for (i, (g, w)) in got.iter().zip(want).enumerate() {
            assert!(
                g.0 == w.0 && (g.1 - w.1).abs() < 0.5,
                "{name} line {}: ours page {} at {}, AppleWorks page {} at {}",
                i + 1,
                g.0,
                g.1,
                w.0,
                w.1
            );
        }
    }
}
