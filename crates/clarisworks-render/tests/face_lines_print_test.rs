//! Underlined, outlined and shadowed lines against AppleWorks's own prints (ADR 0070):
//! synthetic documents AppleWorks 6 made through `AppleScript`
//! (`tools/emulator/underline_specs.py` with `guest/inline-documents.applescript`; one-line
//! paragraphs of synthetic words, some underlined, one outlined, one shadowed), laid out by us,
//! every baseline compared with the one AppleWorks printed (`fixtures/face-lines/aw-baselines.tsv`,
//! read off its `PostScript`).

use std::collections::BTreeMap;
use std::path::PathBuf;

use clarisworks::{parse, Encoding};
use clarisworks_render::build_pages;
use clarisworks_render::model::RenderItem;

fn fixtures() -> PathBuf {
    PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("cargo sets the manifest dir"))
        .join("tests/fixtures/face-lines")
}

/// AppleWorks's baselines per document, top to bottom.
fn printed() -> BTreeMap<String, Vec<f32>> {
    let text = std::fs::read_to_string(fixtures().join("aw-baselines.tsv")).expect("baselines");
    let mut out: BTreeMap<String, Vec<f32>> = BTreeMap::new();
    for line in text.lines().filter(|l| !l.starts_with('#')) {
        let fields: Vec<&str> = line.split('\t').collect();
        out.entry(fields[0].to_string())
            .or_default()
            .push(fields[2].parse().expect("baseline"));
    }
    out
}

/// Our baselines of the body text, top to bottom (one page).
fn ours(name: &str) -> Vec<f32> {
    let bytes = std::fs::read(fixtures().join(format!("{name}.cwk"))).expect("fixture");
    let pages = build_pages(&parse(&bytes).expect("parses"), Encoding::MacRoman).expect("renders");
    pages[0]
        .items
        .iter()
        .filter_map(|item| match item {
            RenderItem::TextBlock(block) => Some(block.lines.iter().map(|l| l.baseline)),
            _ => None,
        })
        .flatten()
        .collect()
}

#[test]
fn every_line_sits_on_appleworks_s_baseline() {
    let printed = printed();
    assert_eq!(printed.len(), 5, "five documents");
    for (name, want) in &printed {
        let got = ours(name);
        assert_eq!(got.len(), want.len(), "{name}: line count");
        for (i, (g, w)) in got.iter().zip(want).enumerate() {
            assert!(
                (g - w).abs() < 0.5,
                "{name} line {}: ours {g}, AppleWorks {w}",
                i + 1
            );
        }
    }
}
