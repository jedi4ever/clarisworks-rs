//! Document metadata for the PDF info dictionary and the HTML `<head>`: the summary the
//! file stores (title, author, description, keywords; `clarisworks::DocumentSummary`).

use clarisworks::{Document, Encoding};

/// Decoded summary fields; `None` / empty when the document does not set them.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentInfo {
    /// The document's title.
    pub title: Option<String>,
    /// The document's author.
    pub author: Option<String>,
    /// The document's description.
    pub description: Option<String>,
    /// The document's keywords.
    pub keywords: Option<String>,
    /// The document's category.
    pub category: Option<String>,
    /// The document's version.
    pub version: Option<String>,
    /// Link targets and bookmark names (ADR 0028).
    pub links: crate::links::LinkTable,
    /// The body's headings, the PDF outline of a document without bookmarks (filled by
    /// [`DocumentInfo::for_pdf`]).
    pub headings: Vec<crate::markdown_writer::outline::HeadingEntry>,
    /// Page Setup's Reduce or Enlarge: the PDF, HTML and SVG pages are the physical sheet
    /// and their content is scaled by this factor (ADR 0039, 0049).
    pub print_scale: Option<PrintScale>,
}

/// A print scale factor (0.5 for a 50 % reduction); compared bit for bit.
#[derive(Debug, Clone, Copy)]
pub struct PrintScale(pub f32);

impl PartialEq for PrintScale {
    fn eq(&self, other: &Self) -> bool {
        self.0.to_bits() == other.0.to_bits()
    }
}

impl Eq for PrintScale {}

/// Page Setup's Reduce or Enlarge of `doc`: every writer draws the pages scaled onto the
/// sheet by it (ADR 0039, 0049).
#[must_use]
pub fn print_scale(doc: &Document) -> Option<PrintScale> {
    doc.page
        .as_ref()
        .and_then(|page| page.print.as_ref()?.print_scale())
        .map(PrintScale)
}

impl DocumentInfo {
    /// The summary of `doc` decoded with `encoding`; blank fields are left out.
    #[must_use]
    pub fn from_document(doc: &Document, encoding: Encoding) -> Self {
        let links = crate::links::LinkTable::from_document(doc, encoding);
        let print_scale = print_scale(doc);
        let Some(summary) = &doc.summary else {
            return DocumentInfo {
                links,
                print_scale,
                ..DocumentInfo::default()
            };
        };
        let text = |bytes: &[u8]| {
            let decoded = encoding.decode(bytes);
            let cleaned: String = decoded
                .chars()
                .filter(|c| !c.is_control() || *c == '\t')
                .collect();
            let trimmed = cleaned.trim();
            (!trimmed.is_empty()).then(|| trimmed.to_string())
        };
        DocumentInfo {
            title: text(&summary.title),
            author: text(&summary.author),
            description: text(&summary.description),
            keywords: text(&summary.keywords),
            category: text(&summary.category),
            version: text(&summary.version),
            links,
            headings: Vec::new(),
            print_scale,
        }
    }

    /// [`DocumentInfo::from_document`] plus, when the document has no bookmarks, the body's
    /// headings for the PDF outline (ADR 0028).
    #[must_use]
    pub fn for_pdf(doc: &Document, encoding: Encoding) -> Self {
        let mut info = DocumentInfo::from_document(doc, encoding);
        if !doc
            .marks
            .iter()
            .any(|m| m.kind == clarisworks::MarkKind::Bookmark)
        {
            info.headings = crate::markdown_writer::outline::body_headings(doc, encoding);
        }
        info
    }

    /// The PDF metadata: title, authors, description (the summary's description, else its
    /// category) and keywords.
    pub(crate) fn to_krilla(&self) -> krilla::metadata::Metadata {
        let mut metadata = krilla::metadata::Metadata::new();
        if let Some(title) = &self.title {
            metadata = metadata.title(title.clone());
        }
        if let Some(author) = &self.author {
            metadata = metadata.authors(vec![author.clone()]);
        }
        if let Some(description) = self.description.as_ref().or(self.category.as_ref()) {
            metadata = metadata.description(description.clone());
        }
        if let Some(keywords) = &self.keywords {
            metadata = metadata.keywords(vec![keywords.clone()]);
        }
        metadata
    }
}

#[cfg(test)]
mod tests {
    use super::DocumentInfo;
    use clarisworks::{parse, DocumentSummary, Encoding};

    fn doc_with(summary: DocumentSummary) -> clarisworks::Document {
        let mut bytes = vec![0u8; 512];
        bytes[0] = 5;
        bytes[1] = 7;
        bytes[2] = 0xe1;
        bytes[4..8].copy_from_slice(b"BOBO");
        let mut doc = parse(&bytes).unwrap();
        doc.summary = Some(summary);
        doc
    }

    #[test]
    fn decodes_and_trims_fields_and_drops_blank_ones() {
        let doc = doc_with(DocumentSummary {
            title: b" Caf\x8e ".to_vec(),
            author: b"   ".to_vec(),
            keywords: b"food\x01".to_vec(),
            ..DocumentSummary::default()
        });
        let info = DocumentInfo::from_document(&doc, Encoding::MacRoman);
        assert_eq!(info.title.as_deref(), Some("Café"));
        assert_eq!(info.author, None);
        assert_eq!(info.keywords.as_deref(), Some("food"));
    }

    #[test]
    fn no_summary_gives_empty_info() {
        let mut doc = doc_with(DocumentSummary::default());
        doc.summary = None;
        assert_eq!(
            DocumentInfo::from_document(&doc, Encoding::MacRoman),
            DocumentInfo::default()
        );
    }
}
