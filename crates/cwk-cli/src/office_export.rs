//! `cwk docx` and `cwk xlsx`: Word and Excel files with `clarisworks-office` (ADR 0078).

use crate::args::Command;
use crate::image_export::file_stem;
use clarisworks::Document;
use clarisworks_office::OfficeOptions;
use std::fmt::Write;
use std::path::{Path, PathBuf};

/// Writes `doc` as DOCX to `--out` or `<stem>.docx`; returns the message to print.
pub fn export_docx(doc: &Document, command: &Command) -> Result<String, String> {
    let options = options(doc, command)?;
    let bytes = clarisworks_office::docx(doc, &options).map_err(|e| e.to_string())?;
    let out = output_path(command, "docx");
    std::fs::write(&out, &bytes).map_err(|e| format!("{}: {e}", out.display()))?;
    Ok(format!("wrote {} ({} bytes)\n", out.display(), bytes.len()))
}

/// Writes every spreadsheet and database of `doc` as XLSX; prints what the formulas became.
pub fn export_xlsx(doc: &Document, command: &Command) -> Result<String, String> {
    let options = options(doc, command)?;
    let (bytes, report) = clarisworks_office::xlsx(doc, &options).map_err(|e| e.to_string())?;
    let out = output_path(command, "xlsx");
    std::fs::write(&out, &bytes).map_err(|e| format!("{}: {e}", out.display()))?;
    let plural = if report.sheets == 1 { "" } else { "s" };
    let mut message = format!(
        "wrote {} ({} sheet{plural}, {} cells, {} bytes)\n",
        out.display(),
        report.sheets,
        report.cells,
        bytes.len()
    );
    if report.formulas > 0 {
        let _ = writeln!(
            message,
            "formulas: {} of {} written as Excel formulas, the others as their saved results",
            report.formulas_translated, report.formulas
        );
        for (reason, count) in &report.untranslated {
            let _ = writeln!(message, "  {count} kept as values: {reason}");
        }
    }
    Ok(message)
}

fn options(doc: &Document, command: &Command) -> Result<OfficeOptions, String> {
    let now = crate::clock::render_options()?.now;
    let mut options = OfficeOptions::default().encoding(command.encoding.resolve(doc));
    if let Some(now) = now {
        options = options.now(now);
    }
    Ok(options)
}

fn output_path(command: &Command, extension: &str) -> PathBuf {
    command.out_file.as_ref().map_or_else(
        || PathBuf::from(format!("{}.{extension}", file_stem(Path::new(&command.path)))),
        PathBuf::from,
    )
}
