//! `cwk html`: renders the document as one self-contained HTML page per document, from the
//! same layout as `cwk pdf` (ADR 0018).

use crate::args::Command;
use crate::image_export::file_stem;
use clarisworks::Document;
use std::path::{Path, PathBuf};

/// Renders `doc` and writes it to `--out` or `<stem>.html`; returns the message to print.
pub fn export_html(doc: &Document, command: &Command) -> Result<String, String> {
    let encoding = command.encoding.resolve(doc);
    let options = crate::clock::render_options()?.slide_notes(command.slide_notes);
    let pages =
        clarisworks_render::build_pages_with_options(doc, encoding, &options).map_err(|e| e.to_string())?;
    let stem = file_stem(Path::new(&command.path));
    let info = clarisworks_render::DocumentInfo::from_document(doc, encoding);
    let html = clarisworks_render::write_html_with_info(
        &pages,
        &stem,
        &info,
        clarisworks_render::HtmlImages::Original,
    );
    let out = command
        .out_file
        .as_ref()
        .map_or_else(|| PathBuf::from(format!("{stem}.html")), PathBuf::from);
    std::fs::write(&out, &html).map_err(|e| format!("{}: {e}", out.display()))?;
    let plural = if pages.len() == 1 { "" } else { "s" };
    Ok(format!(
        "wrote {} ({} page{plural}, {} bytes)\n",
        out.display(),
        pages.len(),
        html.len()
    ))
}
