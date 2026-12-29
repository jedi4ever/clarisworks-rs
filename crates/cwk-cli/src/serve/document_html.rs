//! The document tab's HTML, shown in a sandboxed `<iframe>` from `/html`.

use clarisworks::{Document, Encoding};

/// The document as one self-contained HTML page: the renderer's pages, real text, pictures
/// inline, shapes as SVG, no script (see `clarisworks_pdf::render_html`, ADR 0018).
///
/// # Errors
///
/// The renderer's message when the document cannot be laid out.
pub fn document_html(doc: &Document, encoding: Encoding) -> Result<String, String> {
    let options = crate::clock::render_options()?;
    clarisworks_pdf::render_html_with(doc, encoding, &options).map_err(|e| e.to_string())
}
