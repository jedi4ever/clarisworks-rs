//! `cwk pdf`: renders the document to PDF with `clarisworks-render` (pure Rust, ADR 0016).

use crate::args::Command;
use crate::image_export::file_stem;
use clarisworks::Document;
use std::path::{Path, PathBuf};

/// Renders `doc` and writes it to `--out` or `<stem>.pdf`; returns the message to print.
pub fn export_pdf(doc: &Document, command: &Command) -> Result<String, String> {
    let encoding = command.encoding.resolve(doc);
    let options = crate::clock::render_options()?.slide_notes(command.slide_notes);
    let pages =
        clarisworks_render::build_pages_with_options(doc, encoding, &options).map_err(|e| e.to_string())?;
    let info = clarisworks_render::DocumentInfo::for_pdf(doc, encoding);
    let pdf = clarisworks_render::write_pdf_with_info(&pages, &info).map_err(|e| e.to_string())?;
    let out = output_path(command);
    std::fs::write(&out, &pdf).map_err(|e| format!("{}: {e}", out.display()))?;
    let plural = if pages.len() == 1 { "" } else { "s" };
    let mut message = format!(
        "wrote {} ({} page{plural}, {} bytes)\n",
        out.display(),
        pages.len(),
        pdf.len()
    );
    for warning in clarisworks_render::Converter::new(doc)
        .encoding(encoding)
        .warnings()
    {
        message.push_str("warning: ");
        message.push_str(&warning);
        message.push('\n');
    }
    Ok(message)
}

fn output_path(command: &Command) -> PathBuf {
    command.out_file.as_ref().map_or_else(
        || PathBuf::from(format!("{}.pdf", file_stem(Path::new(&command.path)))),
        PathBuf::from,
    )
}
