//! `cwk-differential [corpus-dir]`
//!
//! Runs the parser over every corpus file and compares it with libmwaw:
//! plain text against `corpus/oracle/` (`reports/differential.md`),
//! pictures against `corpus/oracle-images/` (`reports/images.md`) and
//! table CSV against `corpus/oracle-csv/` (`reports/tables.md`); it also
//! lists detected text encodings (`reports/encodings.md`). Page size and
//! margins are compared with `corpus/oracle-pages/` when it exists
//! (`reports/pages.md`). Fails when results fall behind the committed
//! baselines in `reports/`.

mod cell_compare;
mod cell_dates;
mod compare;
mod corpus;
mod csv;
mod encodings;
mod images;
mod images_report;
mod pages;
mod pages_report;
mod quirk_apply;
mod quirks;
mod report;
mod tables;
mod tables_report;

use std::path::{Path, PathBuf};
use std::process::ExitCode;

const TEXT_BASELINE: &str = "reports/differential-baseline.txt";
const ADJUSTED_TEXT_BASELINE: &str = "reports/differential-adjusted-baseline.txt";
const QUIRKS: &str = "reports/libmwaw-quirks.tsv";
const MISSED_PICTURES_BASELINE: &str = "reports/images-baseline.txt";
const EXPECTED_ENCODINGS: &str = "reports/encodings-expected.txt";
const TABLES_BASELINE: &str = "reports/tables-baseline.txt";
const PAGES_BASELINE: &str = "reports/pages-baseline.txt";

fn main() -> ExitCode {
    let root = PathBuf::from(std::env::args().nth(1).unwrap_or_else(|| "corpus".into()));
    match run(&root) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(message) => {
            eprintln!("cwk-differential: {message}");
            ExitCode::from(2)
        }
    }
}

/// Writes both reports; `Ok(false)` means a baseline was not met.
fn run(root: &Path) -> Result<bool, String> {
    let quirks = quirks::read(QUIRKS)?;
    let mut text_results = corpus::compare_all(root)?;
    let mut stale = quirk_apply::apply_text(&mut text_results, &quirks);
    let text = report::Summary::of(&text_results);
    write_report(
        "reports/differential.md",
        &report::markdown(&text, &text_results, &stale),
    )?;
    println!("{}", text.one_line());

    let names = corpus::file_names(root)?;
    let image_results = images::compare_all(root, &names);
    let pictures = images_report::ImageSummary::of(&image_results);
    write_report(
        "reports/images.md",
        &images_report::markdown(&pictures, &image_results),
    )?;
    println!("{}", pictures.one_line());

    let detected = encodings::detect_all(root, &names);
    write_report("reports/encodings.md", &encodings::markdown(&detected))?;
    println!("{}", encodings::one_line(&detected));
    let mut table_results = tables::compare_all(root, &names);
    let table_stale = quirk_apply::apply_tables(&mut table_results, &quirks);
    let table_summary = tables_report::TableSummary::of(&table_results);
    write_report(
        "reports/tables.md",
        &tables_report::markdown(&table_summary, &table_results, &table_stale),
    )?;
    stale.extend(table_stale);
    println!("{}", table_summary.one_line());

    let mut ok = check_pages(root, &names)?;
    if encodings::non_mac_roman(&detected) != encodings::read_expected(EXPECTED_ENCODINGS) {
        eprintln!("regression: files detected as non-Mac-Roman differ from {EXPECTED_ENCODINGS}");
        ok = false;
    }
    if let Some(min) = read_baseline(TEXT_BASELINE).filter(|min| text.matching < *min) {
        eprintln!(
            "regression: {} files match libmwaw's text, baseline is {min}",
            text.matching
        );
        ok = false;
    }
    if let Some(min) = read_baseline(ADJUSTED_TEXT_BASELINE).filter(|min| text.adjusted() < *min) {
        eprintln!(
            "regression: {} files match libmwaw's text or differ by reviewed quirks, baseline is {min}",
            text.adjusted()
        );
        ok = false;
    }
    for line in &stale {
        eprintln!("stale entry in {QUIRKS}: {line}");
        ok = false;
    }
    if let Some(max) = read_baseline(MISSED_PICTURES_BASELINE).filter(|max| pictures.missed > *max) {
        eprintln!(
            "regression: {} pictures missed, baseline allows {max}",
            pictures.missed
        );
        ok = false;
    }
    if let Some(min) = read_baseline(TABLES_BASELINE).filter(|min| table_summary.matching < *min) {
        eprintln!(
            "regression: {} tables match libmwaw's CSV, baseline is {min}",
            table_summary.matching
        );
        ok = false;
    }
    Ok(ok)
}

/// Writes the page report; `Ok(false)` when below its baseline. Skipped
/// (true) when the corpus has no page oracle.
fn check_pages(root: &Path, names: &[String]) -> Result<bool, String> {
    let Some(results) = pages::compare_all(root, names) else {
        println!("pages: no corpus/oracle-pages (run make page-oracle), skipped");
        return Ok(true);
    };
    let summary = pages_report::PageSummary::of(&results);
    write_report("reports/pages.md", &pages_report::markdown(&summary, &results))?;
    println!("{}", summary.one_line());
    if let Some(min) = read_baseline(PAGES_BASELINE).filter(|min| summary.matching < *min) {
        eprintln!(
            "regression: {} files match libmwaw's pages, baseline is {min}",
            summary.matching
        );
        return Ok(false);
    }
    Ok(true)
}

fn write_report(path: &str, content: &str) -> Result<(), String> {
    std::fs::write(path, content).map_err(|e| format!("{path}: {e}"))
}

fn read_baseline(path: &str) -> Option<usize> {
    std::fs::read_to_string(path).ok()?.trim().parse().ok()
}
