//! WebAssembly bindings: hand the file's bytes in, get JSON, text, PDF, HTML or Markdown out.
//! The JavaScript API, building and loading are described in `docs/javascript.md`.
//!
//! Build: `cargo build -p clarisworks-wasm --target wasm32-unknown-unknown --release`
//! then `wasm-bindgen --target web` on the `.wasm` for the JS glue (`make web` does both).
//! `ViewerDocument` is the object API: parse once, then ask for each output. The one-shot
//! functions (`plainText`, `renderPdf`, …) are conveniences that parse again on every call.
//! Both parse under `Limits::default()`: the bytes come from users' files.

#![warn(missing_docs)]

mod convert;
/// The static web viewer's model (ADR 0032), testable natively.
#[cfg(feature = "pdf")]
pub mod viewer;
#[cfg(feature = "pdf")]
mod viewer_bindings;
#[cfg(feature = "office")]
mod viewer_office_bindings;
#[cfg(feature = "pdf")]
mod viewer_page_bindings;
// Only for its `wasm` feature (the clock through JavaScript, Cargo.toml).
#[cfg(all(feature = "office", target_arch = "wasm32"))]
use rust_xlsxwriter as _;
/// The viewer's JavaScript classes, nameable from Rust too (ADR 0037).
#[cfg(feature = "pdf")]
pub use viewer_bindings::{ViewerDocument, ViewerFile};

use wasm_bindgen::prelude::*;

/// The whole parsed document as pretty-printed JSON.
///
/// # Errors
///
/// Throws in JavaScript when the bytes are not a ClarisWorks file.
#[wasm_bindgen(js_name = parseToJson)]
pub fn parse_to_json(bytes: &[u8]) -> Result<String, JsError> {
    convert::to_json(bytes).map_err(|e| JsError::new(&e))
}

/// The body text; `encoding` is `auto` (detect), `mac-roman`, `windows-1252`
/// or `shift-jis`.
///
/// # Errors
///
/// Throws for an unknown encoding name or a file that is not ClarisWorks.
#[wasm_bindgen(js_name = plainText)]
pub fn plain_text(bytes: &[u8], encoding: &str) -> Result<String, JsError> {
    convert::to_plain_text(bytes, encoding).map_err(|e| JsError::new(&e))
}

/// The document rendered as PDF (a `Uint8Array` in JavaScript); `encoding` as for
/// [`plain_text`]. Fonts are bundled: with this export (cargo feature `pdf`, on by
/// default) the module is about 7.5 MB instead of 0.26 MB (ADR 0016).
///
/// # Errors
///
/// Throws for an unknown encoding name or a file that is not ClarisWorks.
#[cfg(feature = "pdf")]
#[wasm_bindgen(js_name = renderPdf)]
pub fn render_pdf(bytes: &[u8], encoding: &str) -> Result<Vec<u8>, JsError> {
    convert::to_pdf(bytes, encoding).map_err(|e| JsError::new(&e))
}

/// The document rendered as one self-contained HTML document (a string; same layout as
/// [`render_pdf`], real selectable text, pictures as `data:` URIs, no script). Show it in an
/// `<iframe sandbox srcdoc>` or a blob URL. `encoding` as for [`plain_text`]; cargo
/// feature `pdf` (ADR 0018).
///
/// # Errors
///
/// Throws for an unknown encoding name or a file that is not ClarisWorks.
#[cfg(feature = "pdf")]
#[wasm_bindgen(js_name = renderHtml)]
pub fn render_html(bytes: &[u8], encoding: &str) -> Result<String, JsError> {
    convert::to_html(bytes, encoding).map_err(|e| JsError::new(&e))
}

/// The document as Markdown (CommonMark + GFM tables and footnotes, in reading order;
/// ADR 0026): a string, with `\[picture N\]` placeholders for pictures. `encoding` as for
/// [`plain_text`]; cargo feature `pdf` (the writer lives in `clarisworks-render`).
///
/// # Errors
///
/// Throws for an unknown encoding name or a file that is not ClarisWorks.
#[cfg(feature = "pdf")]
#[wasm_bindgen(js_name = renderMarkdown)]
pub fn render_markdown(bytes: &[u8], encoding: &str) -> Result<String, JsError> {
    convert::to_markdown(bytes, encoding).map_err(|e| JsError::new(&e))
}

/// One SVG document per page of the drawing layout (an array of strings in JavaScript), as
/// `cwk svg` writes them; `encoding` as for [`plain_text`]; cargo feature `pdf`.
///
/// # Errors
///
/// Throws for an unknown encoding name or a file that is not ClarisWorks.
#[cfg(feature = "pdf")]
#[wasm_bindgen(js_name = renderSvg)]
pub fn render_svg(bytes: &[u8], encoding: &str) -> Result<Vec<String>, JsError> {
    convert::to_svg(bytes, encoding).map_err(|e| JsError::new(&e))
}
