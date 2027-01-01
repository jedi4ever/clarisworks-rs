//! The static web viewer's model (`web/`, ADR 0032): a document parsed once under
//! [`Limits::default`] (the bytes are untrusted), then every tab rendered from it. Kept free
//! of wasm types so it is tested natively; `bindings.rs` wraps it for JavaScript.

mod facts;
mod markdown_preview;
mod named_file;
#[cfg(feature = "office")]
mod office;
mod pages;
mod pictures;
mod stem;

pub use markdown_preview::markdown_preview;
pub use named_file::NamedFile;

use clarisworks::{parse_with, Document, Encoding, EncodingChoice, Limits};
use clarisworks_render::{ConversionTime, Converter, HtmlImages};
use std::cell::RefCell;

/// One parsed document, the clock its date and time fields show, and its last layout (the
/// screen HTML, page count and page thumbnails share it, `pages.rs`).
pub struct OpenedDocument {
    doc: Document,
    stem: String,
    now: Option<ConversionTime>,
    layout: RefCell<Option<pages::Layout>>,
}

impl OpenedDocument {
    /// Parses `bytes` (file `name`) with the default limits.
    ///
    /// # Errors
    ///
    /// The parse error or the limit that was passed, as text.
    pub fn open(bytes: &[u8], name: &str) -> Result<OpenedDocument, String> {
        let doc = parse_with(bytes, &Limits::default()).map_err(|e| e.to_string())?;
        Ok(OpenedDocument {
            doc,
            stem: stem::file_stem(name),
            now: None,
            layout: RefCell::new(None),
        })
    }

    /// The largest file [`OpenedDocument::open`] accepts.
    #[must_use]
    pub fn max_file_bytes() -> usize {
        Limits::default().max_file_bytes
    }

    /// The file name without its extension (the base of every download name).
    #[must_use]
    pub fn stem(&self) -> &str {
        &self.stem
    }

    /// Date and time fields show this local moment (the page's clock; ADR 0024).
    pub fn set_clock(&mut self, year: i32, month: u8, day: u8, hour: u8, minute: u8, second: u8) {
        self.layout.get_mut().take();
        self.now = Some(ConversionTime {
            year,
            month,
            day,
            hour,
            minute,
            second,
        });
    }

    /// The info tab's facts as JSON ([`clarisworks_render::viewer_summary_json`], shared with
    /// `cwk serve`'s `/info.json`).
    #[must_use]
    pub fn summary_json(&self) -> String {
        clarisworks_render::viewer_summary_json(&self.doc)
    }

    /// The whole model as pretty JSON (`cwk json`).
    ///
    /// # Errors
    ///
    /// The serializer's message (not expected).
    pub fn json(&self) -> Result<String, String> {
        serde_json::to_string_pretty(&self.doc).map_err(|e| e.to_string())
    }

    /// The body text (`cwk text`).
    ///
    /// # Errors
    ///
    /// An unknown encoding name.
    pub fn text(&self, encoding: &str) -> Result<String, String> {
        Ok(self.doc.plain_text(self.encoding(encoding)?))
    }

    /// The document as one HTML page; `screen` shrinks pictures to their frames
    /// ([`HtmlImages::FitToFrame`]), else every pixel is kept (the download).
    ///
    /// # Errors
    ///
    /// An unknown encoding name or the renderer's message.
    pub fn html(&self, encoding: &str, screen: bool) -> Result<String, String> {
        if screen {
            return self.screen_html(encoding);
        }
        let converter = self.converter(encoding)?.html_images(HtmlImages::Original);
        converter.html().map_err(|e| e.to_string())
    }

    /// The document as Markdown with picture placeholders (`cwk md`).
    ///
    /// # Errors
    ///
    /// An unknown encoding name.
    pub fn markdown(&self, encoding: &str) -> Result<String, String> {
        Ok(self.converter(encoding)?.markdown())
    }

    /// The document as PDF (`cwk pdf`).
    ///
    /// # Errors
    ///
    /// An unknown encoding name or the renderer's message.
    pub fn pdf(&self, encoding: &str) -> Result<Vec<u8>, String> {
        self.converter(encoding)?.pdf().map_err(|e| e.to_string())
    }

    /// What the layout could not place (shown above the PDF, as `cwk pdf` warns).
    ///
    /// # Errors
    ///
    /// An unknown encoding name.
    pub fn pdf_warnings(&self, encoding: &str) -> Result<Vec<String>, String> {
        Ok(self.converter(encoding)?.warnings())
    }

    /// One SVG document per page of the drawing layout (`cwk svg`).
    ///
    /// # Errors
    ///
    /// An unknown encoding name.
    pub fn svg(&self, encoding: &str) -> Result<Vec<String>, String> {
        Ok(self.converter(encoding)?.svg())
    }

    /// Every spreadsheet, then every database, as CSV (`cwk table --out`).
    ///
    /// # Errors
    ///
    /// An unknown encoding name.
    pub fn tables(&self, encoding: &str) -> Result<Vec<NamedFile>, String> {
        let encoding = self.encoding(encoding)?;
        let csv = |table: &clarisworks::Table| NamedFile {
            name: table.file_name(&self.stem),
            mime: "text/csv;charset=utf-8",
            note: String::new(),
            bytes: table.to_csv(encoding).into_bytes(),
        };
        Ok(self.doc.tables().iter().map(csv).collect())
    }

    /// Pictures, preview, bitmaps and EPS at full resolution (`cwk images --bitmaps`).
    #[must_use]
    pub fn pictures(&self) -> Vec<NamedFile> {
        pictures::picture_files(&self.doc, &self.stem)
    }

    /// A converter with the chosen encoding and the page's clock.
    fn converter(&self, encoding: &str) -> Result<Converter<'_>, String> {
        let converter = Converter::new(&self.doc).encoding(self.encoding(encoding)?);
        Ok(match self.now {
            Some(now) => converter.now(now),
            None => converter,
        })
    }

    fn encoding(&self, name: &str) -> Result<Encoding, String> {
        let choice = EncodingChoice::from_name(name).ok_or(format!("unknown encoding '{name}'"))?;
        Ok(choice.resolve(&self.doc))
    }
}
