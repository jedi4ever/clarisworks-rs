//! `cwk`: inspect and convert ClarisWorks / AppleWorks documents.

mod args;
mod bitmap_export;
mod clock;
mod commands;
mod html_export;
mod image_export;
mod md_args;
mod md_export;
mod pdf_export;
mod serve;
mod summary_info;
mod svg;
mod table_export;

use std::io::Write;
use std::process::ExitCode;

fn main() -> ExitCode {
    let raw: Vec<String> = std::env::args().skip(1).collect();
    let result = match raw.first().map(String::as_str) {
        Some("--help" | "-h" | "help") => Ok(format!("{}\n", args::USAGE)),
        Some("serve") => serve::main(&raw[1..]),
        _ => args::parse(&raw).and_then(|command| commands::run(&command)),
    };
    match result {
        Ok(output) => {
            // A closed pipe (`cwk text f | head`) is not an error worth reporting.
            let _ = std::io::stdout().write_all(output.as_bytes());
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("cwk: {message}");
            ExitCode::from(2)
        }
    }
}
