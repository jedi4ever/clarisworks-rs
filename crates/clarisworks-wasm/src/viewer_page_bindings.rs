//! The page grid's and info pane's JavaScript calls on `ViewerDocument` (ADR 0060): the page
//! count, one page as a screen SVG, the document facts. They share one kept layout with the
//! document tab's screen HTML, so asking for thumbnails does not lay the document out again.

use crate::viewer_bindings::{js, ViewerDocument};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
impl ViewerDocument {
    /// How many pages the document tab, the PDF and the page grid show.
    ///
    /// # Errors
    ///
    /// Throws for an unknown encoding or a layout error.
    #[wasm_bindgen(js_name = pageCount)]
    pub fn page_count(&self, encoding: &str) -> Result<usize, JsError> {
        self.inner.page_count(encoding).map_err(js)
    }

    /// Page `page` (from 1) as an SVG document with pictures shrunk to their frames, for
    /// on-screen thumbnails (`svg()` keeps every pixel).
    ///
    /// # Errors
    ///
    /// Throws for an unknown encoding, a layout error or a page out of range.
    #[wasm_bindgen(js_name = pageSvg)]
    pub fn page_svg(&self, encoding: &str, page: usize) -> Result<String, JsError> {
        self.inner.page_svg(encoding, page).map_err(js)
    }

    /// The info pane's facts as JSON: pages, version, fonts, words, characters, charts,
    /// movies, slides and masters (see `summaryJson()` for the rest).
    ///
    /// # Errors
    ///
    /// Throws for an unknown encoding or a layout error.
    #[wasm_bindgen(js_name = documentInfo)]
    pub fn document_info(&self, encoding: &str) -> Result<String, JsError> {
        self.inner.document_info(encoding).map_err(js)
    }
}
