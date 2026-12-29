//! `cwk-differential [corpus-dir] [report.md]`
//!
//! Runs the parser over every corpus file, compares the plain text with
//! libmwaw's (`corpus/oracle/`), writes a Markdown report and fails when
//! fewer files match than the committed baseline.

mod compare;
mod corpus;
mod report;

use std::path::PathBuf;
use std::process::ExitCode;

const BASELINE_FILE: &str = "reports/differential-baseline.txt";

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let root = PathBuf::from(args.next().unwrap_or_else(|| "corpus".into()));
    let report_path = PathBuf::from(args.next().unwrap_or_else(|| "reports/differential.md".into()));
    let results = match corpus::compare_all(&root) {
        Ok(results) => results,
        Err(message) => {
            eprintln!("cwk-differential: {message}");
            return ExitCode::from(2);
        }
    };
    let summary = report::Summary::of(&results);
    if let Err(e) = std::fs::write(&report_path, report::markdown(&summary, &results)) {
        eprintln!("cwk-differential: {}: {e}", report_path.display());
        return ExitCode::from(2);
    }
    println!("{}", summary.one_line());
    let baseline = std::fs::read_to_string(BASELINE_FILE)
        .ok()
        .and_then(|s| s.trim().parse::<usize>().ok());
    match baseline {
        Some(min) if summary.matching < min => {
            eprintln!(
                "regression: {} matching files, baseline is {min}",
                summary.matching
            );
            ExitCode::FAILURE
        }
        _ => ExitCode::SUCCESS,
    }
}
