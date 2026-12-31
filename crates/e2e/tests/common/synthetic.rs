//! Synthetic documents for the browser tests, built with the parser's own test builders
//! (`crates/clarisworks/tests/support`), never corpus or private files.
// Shared by several test files; each uses only some of the helpers.
#![allow(dead_code)]

use crate::support::bitmap::{bitmap, painting, BitmapSpec};
use crate::support::table::{extended, pascal, sheet_cell_v5, spreadsheet_document, stored};
use crate::support::{document, text_frame, TextFrameSpec};
use std::path::{Path, PathBuf};

/// A generation-5 spreadsheet: a text header and three numbers (the tables tab has a CSV).
pub fn spreadsheet() -> Vec<u8> {
    let mut cells = vec![stored(0, 0, sheet_cell_v5(3, &pascal(b"Item")))];
    for row in 1..4u16 {
        cells.push(stored(0, row, sheet_cell_v5(2, &extended(i64::from(row) * 10))));
    }
    spreadsheet_document(5, &cells)
}

/// A painting with one 4×3 grey bitmap (the pictures tab shows a PNG).
pub fn painting_document() -> Vec<u8> {
    let spec = BitmapSpec {
        zone_id: 7,
        width: 4,
        height: 3,
        palette: (0..=255u8).map(|v| [v, v, v]).collect(),
        pixels: (0..12u8).map(|v| v * 20).collect(),
    };
    painting(&[bitmap(&spec)])
}

/// A generation-6 word-processing letter of 160 paragraphs: several pages (the page grid).
pub fn long_letter() -> Vec<u8> {
    let mut text = "Paragraph of a long synthetic letter with enough words to fill pages.\r".repeat(160);
    text.push('\0');
    document(6, &[text_frame(&TextFrameSpec::main(6, vec![text.as_bytes()]))])
}

/// Writes `files` (name, bytes) into `dir`; returns their paths.
pub fn write_files(dir: &Path, files: Vec<(&str, Vec<u8>)>) -> Vec<PathBuf> {
    files
        .into_iter()
        .map(|(name, bytes)| {
            let path = dir.join(name);
            std::fs::write(&path, bytes).expect("write a synthetic document");
            path
        })
        .collect()
}

/// Writes `sample.cwk` (the committed fixture), `sheet.cwk` and `paint.cwk` into `dir`.
pub fn write_documents(dir: &Path) -> Vec<PathBuf> {
    let sample = std::fs::read(e2e::paths::fixture("sample.cwk")).expect("sample fixture");
    let files = [
        ("sample.cwk", sample),
        ("sheet.cwk", spreadsheet()),
        ("paint.cwk", painting_document()),
    ];
    files
        .into_iter()
        .map(|(name, bytes)| {
            let path = dir.join(name);
            std::fs::write(&path, bytes).expect("write a synthetic document");
            path
        })
        .collect()
}

/// Picks `paths` with the viewer's file input (`#pick-files`, multiple).
pub async fn upload(browser: &e2e::Browser, paths: &[PathBuf]) {
    let input = browser
        .client()
        .find(thirtyfour::By::Css("#pick-files"))
        .await
        .expect("the file input");
    let list: Vec<String> = paths.iter().map(|p| p.display().to_string()).collect();
    input.send_keys(list.join("\n")).await.expect("pick the files");
}

/// Waits until the viewer has opened `name`: its title and tabs show at once, but only an
/// enabled info button says the worker has read it (the grid and pane work, the empty tabs
/// are known).
pub async fn wait_opened(browser: &e2e::Browser, name: &str) {
    let script = format!(
        r#"return document.getElementById("title").textContent === {name:?}
            && !document.querySelector('#tabs button[data-tab="document"]').disabled
            && !document.getElementById("info-button").disabled"#
    );
    browser.wait_js(&script, &format!("{name} to open")).await;
}
