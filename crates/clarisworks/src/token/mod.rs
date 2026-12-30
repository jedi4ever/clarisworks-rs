//! The token block of a text frame: footnote anchors, inline graphics,
//! page-number fields and mail-merge fields, each tied to a character
//! position. Layout: `docs/format/text-tokens.md`.

mod field_names;

use crate::byte_reader::ByteReader;
use crate::text_blocks::Block;
use crate::Generation;
use serde::Serialize;

/// One token: something that sits at a character position in the text
/// instead of (or on top of) a plain character.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Token {
    /// Byte position in the frame's text; the byte there is usually a
    /// control byte (0x02 footnote, 0x03 graphic, 0x06 page number).
    pub position: u32,
    /// What the token stands for.
    pub kind: TokenKind,
    /// File offset of the token's entry.
    pub offset: usize,
}

/// What a token stands for (the 16-bit type word, and for page numbers
/// the variant word after it).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum TokenKind {
    /// Type 0: a footnote; its text is the footnote frame with this zone id.
    Footnote {
        /// The footnote frame's zone id.
        zone_id: u16,
    },
    /// Type 1: an inline graphic (picture or text box group) with this zone id.
    Graphic {
        /// The graphics zone shown.
        zone_id: u16,
    },
    /// Type 2, variant 0: the current page number.
    PageNumber,
    /// Type 2, variant 1: the current section number.
    SectionNumber,
    /// Type 2, variant 2: the page number inside the section.
    SectionPageNumber,
    /// Type 2, variant 3: the number of pages.
    PageCount,
    /// Type 3: a mail-merge (database) field; `name` is in the document's encoding.
    Field {
        /// The field's name (document encoding).
        name: Vec<u8>,
    },
    /// Any other type word (or page-number variant: type 2 is then kept as `Unknown(2)`).
    Unknown(u16),
}

impl Token {
    /// The zone a footnote or inline-graphic token shows.
    #[must_use]
    pub fn linked_zone(&self) -> Option<u16> {
        match self.kind {
            TokenKind::Footnote { zone_id } | TokenKind::Graphic { zone_id } => Some(zone_id),
            _ => None,
        }
    }
}

/// Bytes per entry: 32 up to ClarisWorks 5, 36 in AppleWorks 6
/// (libmwaw `ClarisWksText::readTokens`).
fn entry_size(generation: Generation) -> usize {
    match generation {
        Generation::AppleWorks6 => 36,
        _ => 32,
    }
}

mod field {
    pub const KIND: usize = 4;
    pub const VARIANT: usize = 6;
    pub const ZONE_ID: usize = 8;
}

/// Decodes the token block. Returns the tokens and the offset where the next block
/// (the chunk descriptors) starts: after the field names that follow the
/// block when there are field tokens. A block that does not validate
/// yields no tokens and the next block starts right after it.
pub fn parse_tokens(reader: &ByteReader, block: Block, generation: Generation) -> (Vec<Token>, usize) {
    decode(reader, block, generation).unwrap_or((Vec::new(), block.next))
}

fn decode(reader: &ByteReader, block: Block, generation: Generation) -> Option<(Vec<Token>, usize)> {
    let size = entry_size(generation);
    let body_offset = block.next - block.body.len();
    if !block.body.len().is_multiple_of(size) {
        return None;
    }
    let body = ByteReader::new(block.body);
    let mut tokens = Vec::with_capacity(block.body.len() / size);
    for start in (0..block.body.len()).step_by(size) {
        tokens.push(Token {
            position: body.u32_at(start)?,
            kind: kind_of(&body, start)?,
            offset: body_offset + start,
        });
    }
    let fields = tokens
        .iter()
        .filter(|t| matches!(t.kind, TokenKind::Field { .. }))
        .count();
    let (names, next) = field_names::read(reader, block.next, fields)?;
    let field_kinds = tokens.iter_mut().filter_map(|t| match &mut t.kind {
        TokenKind::Field { name } => Some(name),
        _ => None,
    });
    for (slot, name) in field_kinds.zip(names) {
        *slot = name;
    }
    Some((tokens, next))
}

fn kind_of(entry: &ByteReader, start: usize) -> Option<TokenKind> {
    let zone_id = entry.u16_at(start + field::ZONE_ID)?;
    Some(match entry.u16_at(start + field::KIND)? {
        0 => TokenKind::Footnote { zone_id },
        1 => TokenKind::Graphic { zone_id },
        2 => match entry.u16_at(start + field::VARIANT)? {
            0 => TokenKind::PageNumber,
            1 => TokenKind::SectionNumber,
            2 => TokenKind::SectionPageNumber,
            3 => TokenKind::PageCount,
            _ => TokenKind::Unknown(2),
        },
        3 => TokenKind::Field { name: Vec::new() },
        other => TokenKind::Unknown(other),
    })
}

#[cfg(test)]
mod tests {
    use super::{kind_of, ByteReader, TokenKind};

    fn entry(kind: u16, variant: u16, zone: u16) -> Vec<u8> {
        let mut out = vec![0u8; 32];
        out[4..6].copy_from_slice(&kind.to_be_bytes());
        out[6..8].copy_from_slice(&variant.to_be_bytes());
        out[8..10].copy_from_slice(&zone.to_be_bytes());
        out
    }

    #[test]
    fn page_number_variants_and_other_types() {
        let kind = |k, v, z| kind_of(&ByteReader::new(&entry(k, v, z)), 0).unwrap();
        assert_eq!(kind(0, 0, 7), TokenKind::Footnote { zone_id: 7 });
        assert_eq!(kind(1, 0, 9), TokenKind::Graphic { zone_id: 9 });
        assert_eq!(kind(2, 0, 0), TokenKind::PageNumber);
        assert_eq!(kind(2, 1, 0), TokenKind::SectionNumber);
        assert_eq!(kind(2, 2, 0), TokenKind::SectionPageNumber);
        assert_eq!(kind(2, 3, 0), TokenKind::PageCount);
        assert_eq!(kind(2, 4, 0), TokenKind::Unknown(2));
        assert_eq!(kind(5, 0, 0), TokenKind::Unknown(5));
        assert!(kind_of(&ByteReader::new(&[0u8; 9]), 0).is_none());
    }
}
