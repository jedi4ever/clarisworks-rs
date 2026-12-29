//! The document tab's HTML, shown in a sandboxed `<iframe>` from `/html`.

use clarisworks::{Document, Encoding};
use clarisworks_pdf::HtmlImages;

/// The document as one self-contained HTML page: the renderer's pages, real text, pictures
/// inline, shapes as SVG, no script (see `clarisworks_pdf::render_html`, ADR 0018). On
/// screen pictures are shrunk to the size they are shown at; the download keeps every pixel.
/// Date and time fields show the conversion moment (`crate::clock`).
///
/// # Errors
///
/// The renderer's message when the document cannot be laid out.
pub fn document_html(doc: &Document, encoding: Encoding, images: HtmlImages) -> Result<String, String> {
    let options = clarisworks_pdf::RenderOptions {
        images,
        ..crate::clock::render_options()?
    };
    clarisworks_pdf::render_html_with(doc, encoding, &options).map_err(|e| e.to_string())
}
