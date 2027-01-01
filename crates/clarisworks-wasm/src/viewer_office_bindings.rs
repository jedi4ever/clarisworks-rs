//! The viewer's Word and Excel downloads on `ViewerDocument` (ADR 0078).

use crate::viewer_bindings::{js, ViewerDocument};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
impl ViewerDocument {
    /// The document as DOCX bytes (as `cwk docx`).
    ///
    /// # Errors
    ///
    /// Throws for an unknown encoding or a writer error.
    pub fn docx(&self, encoding: &str) -> Result<Vec<u8>, JsError> {
        self.inner.docx(encoding).map_err(js)
    }

    /// The spreadsheets and databases as XLSX bytes (as `cwk xlsx`).
    ///
    /// # Errors
    ///
    /// Throws for an unknown encoding, a document without tables or a writer error.
    pub fn xlsx(&self, encoding: &str) -> Result<Vec<u8>, JsError> {
        self.inner.xlsx(encoding).map_err(js)
    }
}
