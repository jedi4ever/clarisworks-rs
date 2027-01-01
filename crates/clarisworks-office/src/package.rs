//! The Open Packaging container: named parts in a ZIP file, written deterministically (fixed
//! 1980 entry dates, parts in the order given), so the same document always gives the same
//! bytes.

use std::io::{Cursor, Write};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, DateTime, ZipWriter};

/// One part of a package: its path inside the ZIP and its bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Part {
    /// Path inside the package, e.g. `word/document.xml`.
    pub name: String,
    /// The part's bytes.
    pub bytes: Vec<u8>,
}

impl Part {
    /// A part from text.
    #[must_use]
    pub fn text(name: &str, text: String) -> Part {
        Part {
            name: name.to_string(),
            bytes: text.into_bytes(),
        }
    }
}

/// The ZIP file holding `parts` in order (deflated, dated 1980-01-01 00:00).
///
/// # Errors
///
/// A ZIP error (only for duplicate names, which the writers never make).
pub fn zip_parts(parts: &[Part]) -> Result<Vec<u8>, zip::result::ZipError> {
    let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
    let options = SimpleFileOptions::default()
        .compression_method(CompressionMethod::Deflated)
        .last_modified_time(DateTime::default());
    for part in parts {
        writer.start_file(part.name.as_str(), options)?;
        writer.write_all(&part.bytes)?;
    }
    Ok(writer.finish()?.into_inner())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;

    #[test]
    fn writes_parts_in_order_and_reads_back() {
        let parts = [
            Part::text("[Content_Types].xml", "<Types/>".into()),
            Part::text("word/document.xml", "<w:document/>".into()),
        ];
        let bytes = zip_parts(&parts).unwrap();
        let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
        assert_eq!(archive.file_names().count(), 2);
        let mut text = String::new();
        archive
            .by_name("word/document.xml")
            .unwrap()
            .read_to_string(&mut text)
            .unwrap();
        assert_eq!(text, "<w:document/>");
        assert_eq!(
            archive.by_index(0).unwrap().name().unwrap(),
            "[Content_Types].xml"
        );
    }

    #[test]
    fn the_same_parts_give_the_same_bytes() {
        let parts = [Part::text("a.xml", "<a/>".into())];
        assert_eq!(zip_parts(&parts).unwrap(), zip_parts(&parts).unwrap());
    }

    #[test]
    fn a_duplicate_part_name_is_an_error() {
        let parts = [
            Part::text("a.xml", "<a/>".into()),
            Part::text("a.xml", "<b/>".into()),
        ];
        assert!(zip_parts(&parts).is_err());
    }
}
