//! The fixed file header: generation byte, `BOBO` signature, document kind. A ClarisWorks 5
//! clip-art library has `CWLi` where documents have `BOBO` (`docs/format/libraries.md`).

use crate::byte_reader::ByteReader;
use crate::ParseError;
use serde::Serialize;

/// The product generation stored in byte 0.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Generation {
    /// ClarisWorks 1.
    ClarisWorks1,
    /// ClarisWorks 2 or 3 (same layout; `Header::generation_byte` tells them apart).
    ClarisWorks2To3,
    /// ClarisWorks 4.
    ClarisWorks4,
    /// ClarisWorks 5.
    ClarisWorks5,
    /// AppleWorks 6.
    AppleWorks6,
}

impl Generation {
    fn from_byte(byte: u8) -> Option<Generation> {
        match byte {
            1 => Some(Generation::ClarisWorks1),
            2 | 3 => Some(Generation::ClarisWorks2To3),
            4 => Some(Generation::ClarisWorks4),
            5 => Some(Generation::ClarisWorks5),
            6 => Some(Generation::AppleWorks6),
            _ => None,
        }
    }

    /// Where this generation stores the document-kind byte.
    fn kind_offset(self) -> usize {
        match self {
            Generation::ClarisWorks1 => 242,
            Generation::ClarisWorks2To3 => 248,
            Generation::ClarisWorks4 => 256,
            Generation::ClarisWorks5 => 268,
            Generation::AppleWorks6 => 278,
        }
    }
}

/// Which ClarisWorks environment created the document.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum DocumentKind {
    /// A drawing document.
    Drawing,
    /// A word-processing document.
    WordProcessing,
    /// A spreadsheet document.
    Spreadsheet,
    /// A database document.
    Database,
    /// A painting document.
    Painting,
    /// A presentation document (AppleWorks 6).
    Presentation,
    /// A kind byte with no known meaning.
    Unknown(u8),
}

impl DocumentKind {
    fn from_byte(byte: u8) -> DocumentKind {
        match byte {
            0 => DocumentKind::Drawing,
            1 => DocumentKind::WordProcessing,
            2 => DocumentKind::Spreadsheet,
            3 => DocumentKind::Database,
            4 => DocumentKind::Painting,
            5 => DocumentKind::Presentation,
            other => DocumentKind::Unknown(other),
        }
    }
}

/// The decoded file header.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Header {
    /// The product generation.
    pub generation: Generation,
    /// The raw generation byte (keeps 2 and 3 apart).
    pub generation_byte: u8,
    /// The environment that created the document.
    pub kind: DocumentKind,
}

/// Reads the header; this alone identifies a file as ClarisWorks.
///
/// # Errors
///
/// [`ParseError::Truncated`] when the file ends before the kind byte,
/// [`ParseError::NotClarisWorks`] without the `BOBO` signature, and
/// [`ParseError::UnknownGeneration`] for a generation byte outside 1–6.
pub fn parse_header(bytes: &[u8]) -> Result<Header, ParseError> {
    let reader = ByteReader::new(bytes);
    let signature = reader.slice(4, 4).ok_or(truncated(8, bytes.len()))?;
    let library = signature == LIBRARY_SIGNATURE;
    if signature != b"BOBO" && !library {
        return Err(ParseError::NotClarisWorks);
    }
    let generation_byte = bytes[0];
    let generation =
        Generation::from_byte(generation_byte).ok_or(ParseError::UnknownGeneration(generation_byte))?;
    if library && generation != Generation::ClarisWorks5 {
        return Err(ParseError::NotClarisWorks);
    }
    let offset = generation.kind_offset();
    let kind_byte = reader.u8_at(offset).ok_or(truncated(offset + 1, bytes.len()))?;
    Ok(Header {
        generation,
        generation_byte,
        // A library's entries are drawing objects; its kind byte lies in the header's name
        // buffer (0 in all 54 public libraries, but not a kind).
        kind: if library {
            DocumentKind::Drawing
        } else {
            DocumentKind::from_byte(kind_byte)
        },
    })
}

/// Bytes 4–7 of a clip-art library (ClarisWorks 5 File > Library).
pub(crate) const LIBRARY_SIGNATURE: &[u8] = b"CWLi";

/// True when `bytes` carry the library signature (whether or not the header is usable).
pub(crate) fn has_library_signature(bytes: &[u8]) -> bool {
    bytes.get(4..8) == Some(LIBRARY_SIGNATURE)
}

fn truncated(needed: usize, available: usize) -> ParseError {
    ParseError::Truncated { needed, available }
}
