//! Quick facts about an opened document for the high-level flow (ADR 0038): what it is,
//! its title, its text in the detected encoding, whether it holds pictures.

use crate::{Document, DocumentKind, Encoding, Generation, PictureKind};

impl Document {
    /// Word processing, drawing, spreadsheet, … (from the header).
    #[must_use]
    pub fn kind(&self) -> DocumentKind {
        self.header.kind
    }

    /// The version that saved the file: ClarisWorks 1 to AppleWorks 6 (from the header).
    #[must_use]
    pub fn generation(&self) -> Generation {
        self.header.generation
    }

    /// The text encoding the document most likely uses ([`Document::detect_encoding`]; the
    /// file does not record it).
    #[must_use]
    pub fn encoding(&self) -> Encoding {
        self.detect_encoding()
    }

    /// The body text in reading order with headers, footers and footnotes, decoded with
    /// [`Document::encoding`]: what `cwk text` prints. [`Document::plain_text`] takes an
    /// encoding of your choice.
    #[must_use]
    pub fn text(&self) -> String {
        self.plain_text(self.encoding())
    }

    /// The title from Document Info (v4–6), when one is set.
    #[must_use]
    pub fn title(&self) -> Option<String> {
        self.summary_field(|summary| &summary.title)
    }

    /// The author from Document Info (v4–6), when one is set.
    #[must_use]
    pub fn author(&self) -> Option<String> {
        self.summary_field(|summary| &summary.author)
    }

    /// True when the document holds an embedded picture, a painting bitmap or an EPS
    /// program (the saved preview does not count).
    #[must_use]
    pub fn has_pictures(&self) -> bool {
        let embedded = self.pictures.iter().any(|p| p.kind == PictureKind::Embedded);
        embedded || !self.bitmaps.is_empty() || !self.postscript.is_empty()
    }

    fn summary_field(&self, field: impl Fn(&crate::DocumentSummary) -> &Vec<u8>) -> Option<String> {
        let bytes = field(self.summary.as_ref()?);
        let text = self.encoding().decode(bytes);
        let trimmed = text.trim();
        (!trimmed.is_empty()).then(|| trimmed.to_string())
    }
}
