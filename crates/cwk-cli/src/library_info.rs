//! The library section of `cwk info` (ADR 0073): for a clip-art library, its entry count,
//! creator and creating version, then one line per entry in palette order.

use clarisworks::{Document, Encoding};
use std::fmt::Write;

/// The library lines; empty for a document.
pub fn library_lines(doc: &Document, encoding: Encoding) -> String {
    let Some(library) = &doc.library else {
        return String::new();
    };
    let mut out = format!(
        "library: {} entries (creator {}, created by {})\n",
        library.entries.len(),
        String::from_utf8_lossy(&library.creator),
        hex(&library.created_by)
    );
    for (number, entry) in (1..).zip(&library.entries) {
        let b = entry.bounds;
        let _ = writeln!(
            out,
            "  {number}: \"{}\" {}, {} x {} pt",
            entry.name_text(encoding),
            entry.kind.name(),
            b.width(),
            b.height()
        );
    }
    out
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().fold(String::new(), |mut out, b| {
        let _ = write!(out, "{b:02x}");
        out
    })
}

#[cfg(test)]
mod tests {
    use super::library_lines;
    use clarisworks::Encoding;

    #[test]
    fn a_document_has_no_library_section() {
        let doc = clarisworks::parse(include_bytes!("../../clarisworks/tests/fixtures/hello.cwk")).unwrap();
        assert_eq!(library_lines(&doc, Encoding::MacRoman), "");
    }
}
