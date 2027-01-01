//! The viewer's Word and Excel downloads (ADR 0078): the document as DOCX, and its
//! spreadsheets and databases as XLSX, with the page's clock as the conversion moment.

use super::OpenedDocument;
use clarisworks_office::{OfficeError, OfficeOptions};

impl OpenedDocument {
    fn office_options(&self, encoding: &str) -> Result<OfficeOptions, String> {
        let options = OfficeOptions::default().encoding(self.encoding(encoding)?);
        Ok(match self.now {
            Some(now) => options.now(now),
            None => options,
        })
    }

    /// The document as a Word file.
    ///
    /// # Errors
    ///
    /// An unknown encoding or a writer error, as text.
    pub fn docx(&self, encoding: &str) -> Result<Vec<u8>, String> {
        clarisworks_office::docx(&self.doc, &self.office_options(encoding)?).map_err(text)
    }

    /// The spreadsheets and databases as an Excel file.
    ///
    /// # Errors
    ///
    /// An unknown encoding, a document without tables or a writer error, as text.
    pub fn xlsx(&self, encoding: &str) -> Result<Vec<u8>, String> {
        clarisworks_office::xlsx(&self.doc, &self.office_options(encoding)?)
            .map(|(bytes, _)| bytes)
            .map_err(text)
    }
}

/// A writer error as the text JavaScript sees (by value: `map_err` hands it over).
#[allow(clippy::needless_pass_by_value)]
fn text(error: OfficeError) -> String {
    error.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_letter_has_a_docx_but_no_xlsx() {
        let mut bytes = vec![0u8; 300];
        bytes[0] = 6;
        bytes[4..8].copy_from_slice(b"BOBO");
        bytes[278] = 1;
        let mut opened = OpenedDocument::open(&bytes, "Letter.cwk").unwrap();
        opened.set_clock(2026, 7, 3, 9, 5, 0);
        assert!(opened.docx("auto").unwrap().starts_with(b"PK"));
        assert!(opened.xlsx("auto").unwrap_err().contains("no spreadsheet"));
        assert!(opened.docx("klingon").is_err());
    }
}
