//! The document summary (File > Document Info… in AppleWorks): title, category,
//! description, author, version and keywords.
//!
//! Generations 4–6 keep it in the header: six strings, each a 32-bit length then a Pascal
//! string whose length byte is that length minus one (a zero length is an empty string).
//! It starts at 0x14c (v4), 0x158 (v5) or 0x56c (v6). Sources: libmwaw
//! `ClarisWksDocument::readDSUM` (the field names and order), its debug dumps (the offsets);
//! corpus: the strings validate at these offsets in all 4 + 273 + 55 public and all 1367
//! private v4–6 files. Layout in `docs/format/header.md`.

use crate::byte_reader::ByteReader;
use crate::Generation;
use serde::Serialize;

/// The six summary strings, raw bytes in the document encoding (empty when unset).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct DocumentSummary {
    /// Title.
    pub title: Vec<u8>,
    /// Category.
    pub category: Vec<u8>,
    /// Description.
    pub description: Vec<u8>,
    /// Author.
    pub author: Vec<u8>,
    /// Version.
    pub version: Vec<u8>,
    /// Keywords.
    pub keywords: Vec<u8>,
}

impl DocumentSummary {
    /// The fields with their names, in file order.
    #[must_use]
    pub fn fields(&self) -> [(&'static str, &[u8]); 6] {
        [
            ("title", &self.title),
            ("category", &self.category),
            ("description", &self.description),
            ("author", &self.author),
            ("version", &self.version),
            ("keywords", &self.keywords),
        ]
    }
}

/// Longest string libmwaw accepts (its zone is 6 × 260 bytes).
const MAX_STRING: usize = 256;

/// Reads the header summary; `None` for v1–3, when a string does not validate, or when
/// every string is empty.
pub fn parse_summary(reader: &ByteReader, generation: Generation) -> Option<DocumentSummary> {
    let mut at = match generation {
        Generation::ClarisWorks4 => 0x14c,
        Generation::ClarisWorks5 => 0x158,
        Generation::AppleWorks6 => 0x56c,
        Generation::ClarisWorks1 | Generation::ClarisWorks2To3 => return None,
    };
    let mut strings: [Vec<u8>; 6] = Default::default();
    for string in &mut strings {
        let size = reader.u32_at(at)? as usize;
        if size > 0 {
            let len = usize::from(reader.u8_at(at + 4)?);
            if size > MAX_STRING || len + 1 != size {
                return None;
            }
            *string = reader.slice(at + 5, len)?.to_vec();
        }
        at += 4 + size;
    }
    if strings.iter().all(Vec::is_empty) {
        return None;
    }
    let [title, category, description, author, version, keywords] = strings;
    Some(DocumentSummary {
        title,
        category,
        description,
        author,
        version,
        keywords,
    })
}
