//! `cwk-differential [corpus-dir]`
//!
//! Runs the parser over every corpus file and compares it with libmwaw:
//! plain text against `corpus/oracle/` (`reports/differential.md`) and
//! pictures against `corpus/oracle-images/` (`reports/images.md`) and
//! table CSV against `corpus/oracle-csv/` (`reports/tables.md`). Fails
//! when results fall behind the committed baselines in `reports/`.

mod cell_compare;
mod compare;
mod corpus;
mod csv;
mod images;
mod images_report;
mod report;
mod tables;
mod tables_report;

use std::path::{Path, PathBuf};
use std::process::ExitCode;

const TEXT_BASELINE: &str = "reports/differential-baseline.txt";
const MISSED_PICTURES_BASELINE: &str = "reports/images-baseline.txt";
const TABLES_BASELINE: &str = "reports/tables-baseline.txt";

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
    let text_results = corpus::compare_all(root)?;
    let text = report::Summary::of(&text_results);
    write_report("reports/differential.md", &report::markdown(&text, &text_results))?;
    println!("{}", text.one_line());

    let names = corpus::file_names(root)?;
    let image_results = images::compare_all(root, &names);
    let pictures = images_report::ImageSummary::of(&image_results);
    write_report(
        "reports/images.md",
        &images_report::markdown(&pictures, &image_results),
    )?;
    println!("{}", pictures.one_line());

    let table_results = tables::compare_all(root, &names);
    let table_summary = tables_report::TableSummary::of(&table_results);
    write_report(
        "reports/tables.md",
        &tables_report::markdown(&table_summary, &table_results),
    )?;
    println!("{}", table_summary.one_line());

    let mut ok = true;
    if let Some(min) = read_baseline(TEXT_BASELINE).filter(|min| text.matching < *min) {
        eprintln!(
            "regression: {} files match libmwaw's text, baseline is {min}",
            text.matching
        );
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

fn write_report(path: &str, content: &str) -> Result<(), String> {
    std::fs::write(path, content).map_err(|e| format!("{path}: {e}"))
}

fn read_baseline(path: &str) -> Option<usize> {
    std::fs::read_to_string(path).ok()?.trim().parse().ok()
}
