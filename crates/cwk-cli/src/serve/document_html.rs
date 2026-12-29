//! The document tab's HTML, shown in a sandboxed `<iframe>` from `/html`.

use crate::image_export::to_png;
use clarisworks::{Document, Encoding, PictureKind};
use std::fmt::Write;

/// The document as one HTML page. Until `render_html` is merged: a note, the saved preview
/// picture and the plain text.
///
/// # Errors
///
/// A message when rendering fails (never today).
// Fallible on purpose: `render_html` returns a `Result`, so wiring it in is one line.
#[allow(clippy::unnecessary_wraps)]
pub fn document_html(doc: &Document, encoding: Encoding) -> Result<String, String> {
    // TODO(render_html): after merging branch `feat/html`, replace this whole body with
    //     clarisworks_pdf::render_html(doc, encoding).map_err(|e| e.to_string())
    // and delete `interim_html` below (and its test).
    Ok(interim_html(doc, encoding))
}

/// Interim document view: a "not yet" note, the saved preview and the plain text.
fn interim_html(doc: &Document, encoding: Encoding) -> String {
    let mut body = String::from(
        "<p class=\"note\">The HTML rendering of documents is not available yet; it arrives \
with <code>render_html</code>. Until then this tab shows the saved preview and the text; \
the <b>pdf</b> tab shows the layout.</p>",
    );
    if let Some(preview) = doc.pictures.iter().find(|p| p.kind == PictureKind::Preview) {
        if let Ok(png) = to_png(&preview.data) {
            let _ = write!(
                body,
                "<img alt=\"preview\" src=\"data:image/png;base64,{}\">",
                base64(&png)
            );
        }
    }
    let text = doc.plain_text(encoding);
    let _ = write!(body, "<pre>{}</pre>", super::html::esc(&text));
    format!(
        "<!doctype html><html><head><meta charset=\"utf-8\"><style>\
body{{font:14px/1.4 system-ui,sans-serif;margin:1em}}pre{{white-space:pre-wrap}}\
.note{{color:#555;border-left:4px solid #ccc;padding-left:.6em}}img{{max-width:100%;border:1px solid #ddd}}\
</style></head><body>{body}</body></html>"
    )
}

/// Standard base64 with padding.
#[must_use]
pub fn base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b = [chunk[0], *chunk.get(1).unwrap_or(&0), *chunk.get(2).unwrap_or(&0)];
        let n = u32::from(b[0]) << 16 | u32::from(b[1]) << 8 | u32::from(b[2]);
        for (index, shift) in [18, 12, 6, 0].into_iter().enumerate() {
            if index <= chunk.len() {
                out.push(char::from(ALPHABET[(n >> shift & 63) as usize]));
            } else {
                out.push('=');
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::base64;

    #[test]
    fn base64_matches_the_rfc_vectors() {
        let vectors = [
            ("", ""),
            ("f", "Zg=="),
            ("fo", "Zm8="),
            ("foo", "Zm9v"),
            ("foobar", "Zm9vYmFy"),
        ];
        for (plain, encoded) in vectors {
            assert_eq!(base64(plain.as_bytes()), encoded);
        }
    }
}
