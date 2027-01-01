//! Exports parsed ClarisWorks / AppleWorks documents as Word (`.docx`) and Excel (`.xlsx`)
//! files, in pure Rust (ADR 0078, guide: `docs/office-export.md`).
//!
//! ```
//! use clarisworks_office::OfficeExt;
//!
//! let doc = clarisworks::open("../clarisworks/tests/fixtures/hello.cwk")?;
//! let docx: Vec<u8> = doc.to_docx()?;
//! assert!(docx.starts_with(b"PK"));
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! Word processing keeps its paragraphs, rulers, styles, header, footer, footnotes, columns
//! and page setup, with frames, pictures and shapes at their page positions; drawings and
//! presentations become one page each with their text in text boxes over a picture of the
//! rest; spreadsheets and databases become tables. XLSX holds every spreadsheet and database
//! with typed values, number formats, column widths and the formulas Excel can read (the
//! saved results otherwise). Options (the text encoding, the moment date fields and the
//! document properties show) go through [`OfficeOptions`].

#![warn(missing_docs)]

mod build;
pub mod docx;
mod error;
mod options;
mod package;
#[cfg(test)]
mod test_doc;
mod units;
mod xlsx;
mod xml;

pub use error::OfficeError;
pub use options::OfficeOptions;
pub use xlsx::XlsxReport;

use clarisworks::{Document, DocumentKind};

/// The DOCX file of `doc`.
///
/// # Errors
///
/// [`OfficeError::Fonts`] when a bundled font fails to load (never in a release build), or a
/// packaging error.
pub fn docx(doc: &Document, options: &OfficeOptions) -> Result<Vec<u8>, OfficeError> {
    let model = build::docx_model(doc, options)?;
    docx::write_docx(&model).map_err(|e| OfficeError::Package(e.to_string()))
}

/// The XLSX file of `doc` and what the export could not keep (formulas left as values).
///
/// # Errors
///
/// [`OfficeError::NoTables`] when `doc` holds no spreadsheet or database, or a writer error.
pub fn xlsx(doc: &Document, options: &OfficeOptions) -> Result<(Vec<u8>, XlsxReport), OfficeError> {
    xlsx::write_xlsx(doc, options)
}

/// Whether `doc` holds a spreadsheet or database, so [`xlsx()`] has something to write.
#[must_use]
pub fn has_tables(doc: &Document) -> bool {
    !doc.spreadsheets.is_empty() || !doc.databases.is_empty()
}

/// Whether XLSX is the natural export of `doc` (a spreadsheet or database document).
#[must_use]
pub fn xlsx_is_natural(doc: &Document) -> bool {
    matches!(
        doc.header.kind,
        DocumentKind::Spreadsheet | DocumentKind::Database
    ) && has_tables(doc)
}

/// Word and Excel exports as methods on a [`Document`], with the default options.
pub trait OfficeExt {
    /// [`docx()`] with [`OfficeOptions::default`].
    ///
    /// # Errors
    ///
    /// As [`docx()`].
    fn to_docx(&self) -> Result<Vec<u8>, OfficeError>;

    /// [`xlsx()`] with [`OfficeOptions::default`], without the report.
    ///
    /// # Errors
    ///
    /// As [`xlsx()`].
    fn to_xlsx(&self) -> Result<Vec<u8>, OfficeError>;
}

impl OfficeExt for Document {
    fn to_docx(&self) -> Result<Vec<u8>, OfficeError> {
        docx(self, &OfficeOptions::default())
    }

    fn to_xlsx(&self) -> Result<Vec<u8>, OfficeError> {
        xlsx(self, &OfficeOptions::default()).map(|(bytes, _)| bytes)
    }
}

/// The example of `docs/office-export.md`, compiled by `cargo test --doc` (ADR 0036).
#[cfg(doctest)]
#[doc = include_str!("../../../docs/office-export.md")]
pub struct OfficeGuideExamples;
