//! `cwk`: inspect and convert ClarisWorks / AppleWorks documents.

mod args;
mod bitmap_export;
mod build_info;
#[cfg(test)]
mod civil_date;
mod cli;
mod clock;
mod commands;
mod help;
mod html_export;
mod image_export;
mod library_info;
mod md_args;
mod md_export;
mod office_export;
mod origin_info;
mod pdf_export;
mod serve;
mod summary_info;
mod svg_export;
mod table_export;
#[cfg(feature = "self-update")]
mod update;
#[cfg(not(feature = "self-update"))]
#[path = "update_off.rs"]
mod update;

use std::io::Write;
use std::process::ExitCode;

fn main() -> ExitCode {
    let raw: Vec<String> = std::env::args().skip(1).collect();
    match cli::dispatch(&raw) {
        Ok(output) => {
            // A closed pipe (`cwk text f | head`) is not an error worth reporting.
            let _ = std::io::stdout().write_all(output.as_bytes());
            ExitCode::SUCCESS
        }
        Err(failure) => {
            let _ = std::io::stderr().write_all(failure.message().as_bytes());
            ExitCode::from(failure.code())
        }
    }
}
