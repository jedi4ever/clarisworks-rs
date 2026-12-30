//! JavaScript bindings of the static web viewer (`web/`, ADR 0032): open a document once in
//! the viewer's Web Worker, then ask it for each tab.

use crate::viewer::{markdown_preview, NamedFile, OpenedDocument};
use wasm_bindgen::prelude::*;

/// A parsed document held by the worker (`new ViewerDocument(bytes, name)`).
#[wasm_bindgen]
pub struct ViewerDocument {
    pub(crate) inner: OpenedDocument,
}

/// A download a tab offers: CSV table or picture file.
#[wasm_bindgen]
pub struct ViewerFile {
    inner: NamedFile,
}

#[allow(clippy::needless_pass_by_value)] // the shape `map_err` hands over
pub(crate) fn js(message: String) -> JsError {
    JsError::new(&message)
}

#[wasm_bindgen]
impl ViewerDocument {
    /// Parses `bytes` (file `name`, used for download names) under the default limits.
    ///
    /// # Errors
    ///
    /// Throws the parse error or the limit that was passed.
    #[wasm_bindgen(constructor)]
    pub fn new(bytes: &[u8], name: &str) -> Result<ViewerDocument, JsError> {
        OpenedDocument::open(bytes, name)
            .map(|inner| ViewerDocument { inner })
            .map_err(js)
    }

    /// The largest file the constructor accepts (`Limits::default().max_file_bytes`).
    #[wasm_bindgen(js_name = maxFileBytes)]
    #[must_use]
    pub fn max_file_bytes() -> usize {
        OpenedDocument::max_file_bytes()
    }

    /// The local moment date and time fields show (month 1-12).
    #[wasm_bindgen(js_name = setClock)]
    pub fn set_clock(&mut self, year: i32, month: u8, day: u8, hour: u8, minute: u8, second: u8) {
        self.inner.set_clock(year, month, day, hour, minute, second);
    }

    /// The info tab's facts as a JSON string.
    #[wasm_bindgen(js_name = summaryJson)]
    #[must_use]
    pub fn summary_json(&self) -> String {
        self.inner.summary_json()
    }

    /// The whole model as pretty JSON.
    ///
    /// # Errors
    ///
    /// Throws the serializer's message.
    pub fn json(&self) -> Result<String, JsError> {
        self.inner.json().map_err(js)
    }

    /// The body text; `encoding` is `auto`, `mac-roman`, `windows-1252` or `shift-jis`.
    ///
    /// # Errors
    ///
    /// Throws for an unknown encoding.
    pub fn text(&self, encoding: &str) -> Result<String, JsError> {
        self.inner.text(encoding).map_err(js)
    }

    /// The document as HTML; `screen` shrinks pictures to their frames, else full resolution.
    ///
    /// # Errors
    ///
    /// Throws for an unknown encoding or a layout error.
    pub fn html(&self, encoding: &str, screen: bool) -> Result<String, JsError> {
        self.inner.html(encoding, screen).map_err(js)
    }

    /// The document as Markdown.
    ///
    /// # Errors
    ///
    /// Throws for an unknown encoding.
    pub fn markdown(&self, encoding: &str) -> Result<String, JsError> {
        self.inner.markdown(encoding).map_err(js)
    }

    /// The Markdown as safe HTML (raw HTML as text, only http/https/mailto links, no images).
    ///
    /// # Errors
    ///
    /// Throws for an unknown encoding.
    #[wasm_bindgen(js_name = markdownPreview)]
    pub fn markdown_preview(&self, encoding: &str) -> Result<String, JsError> {
        self.inner
            .markdown(encoding)
            .map(|md| markdown_preview(&md))
            .map_err(js)
    }

    /// The document as PDF bytes.
    ///
    /// # Errors
    ///
    /// Throws for an unknown encoding or a layout error.
    pub fn pdf(&self, encoding: &str) -> Result<Vec<u8>, JsError> {
        self.inner.pdf(encoding).map_err(js)
    }

    /// The layout's warnings for the PDF and the document tab.
    ///
    /// # Errors
    ///
    /// Throws for an unknown encoding.
    #[wasm_bindgen(js_name = pdfWarnings)]
    pub fn pdf_warnings(&self, encoding: &str) -> Result<Vec<String>, JsError> {
        self.inner.pdf_warnings(encoding).map_err(js)
    }

    /// One SVG document per page of the drawing layout.
    ///
    /// # Errors
    ///
    /// Throws for an unknown encoding.
    pub fn svg(&self, encoding: &str) -> Result<Vec<String>, JsError> {
        self.inner.svg(encoding).map_err(js)
    }

    /// Every spreadsheet and database as a CSV file.
    ///
    /// # Errors
    ///
    /// Throws for an unknown encoding.
    pub fn tables(&self, encoding: &str) -> Result<Vec<ViewerFile>, JsError> {
        let files = self.inner.tables(encoding).map_err(js)?;
        Ok(files.into_iter().map(|inner| ViewerFile { inner }).collect())
    }

    /// Pictures, preview, bitmaps and EPS programs at full resolution.
    #[must_use]
    pub fn pictures(&self) -> Vec<ViewerFile> {
        let files = self.inner.pictures();
        files.into_iter().map(|inner| ViewerFile { inner }).collect()
    }
}

#[wasm_bindgen]
impl ViewerFile {
    /// The download name.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn name(&self) -> String {
        self.inner.name().to_string()
    }

    /// The MIME type.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn mime(&self) -> String {
        self.inner.mime().to_string()
    }

    /// Size, format and offset (empty for tables).
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn note(&self) -> String {
        self.inner.note().to_string()
    }

    /// The bytes (a `Uint8Array` copy).
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn bytes(&self) -> Vec<u8> {
        self.inner.bytes().to_vec()
    }
}
