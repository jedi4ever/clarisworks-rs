//! What a text zone holds besides characters: tokens (footnotes, inline
//! graphics, page numbers, fields) and sections with their column counts.
//! Facts: libmwaw `ClarisWksText::readTokens`, `readTextSection`; see
//! `docs/format/graphics.md` ("Text zones as frames").

use crate::byte_reader::ByteReader;
use crate::text_blocks::{read_block, Block};
use crate::Generation;
use serde::Serialize;

/// The kind word of a token.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum TokenKind {
    Footnote,
    /// An inline graphic; `zone_id` names the zone shown in the text.
    Graphic,
    PageNumber,
    Field,
    Unknown(i16),
}

/// One token of a text zone.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct TextToken {
    /// Character position of the token in the text.
    pub position: u32,
    pub kind: TokenKind,
    /// Zone shown by the token (footnote text, inline graphic), 0 if none.
    pub zone_id: u16,
}

/// One section of a text zone.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct TextSection {
    /// Character position where the section starts.
    pub position: u32,
    /// Page (0-based) where the section starts.
    pub first_page: i16,
    pub columns: u16,
    /// The first page has no header or footer.
    pub has_title_page: bool,
    /// Keeps the previous section's header and footer.
    pub continuous_header_footer: bool,
    /// Zones of the header, left-page header, footer and left-page footer (0 = none).
    pub header_footer: [u16; 4],
}

/// Tokens and sections of a text zone.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct TextFlow {
    pub tokens: Vec<TextToken>,
    /// Sections (empty when the zone stores none).
    pub sections: Vec<TextSection>,
}

const SECTION_RECORD_SIZE_V4: usize = 0x4e;
const SECTION_RECORD_MIN_OLD: usize = 60;
/// Field offsets inside a section record.
mod section {
    pub const FIRST_PAGE: usize = 4;
    pub const COLUMNS: usize = 12;
    pub const TITLE_PAGE: usize = 56;
    pub const CONTINUOUS: usize = 58;
    pub const HEADER_FOOTER: usize = 62;
}

/// Reads the token block body and the section block at `after_chunks`.
#[must_use]
pub fn parse_text_flow(
    reader: &ByteReader,
    tokens: &Block,
    after_chunks: usize,
    generation: Generation,
) -> TextFlow {
    TextFlow {
        tokens: parse_tokens(tokens.body, generation).unwrap_or_default(),
        sections: parse_sections(reader, after_chunks, generation).unwrap_or_default(),
    }
}

fn parse_tokens(body: &[u8], generation: Generation) -> Option<Vec<TextToken>> {
    let size = if generation == Generation::AppleWorks6 {
        36
    } else {
        32
    };
    if body.len() % size != 0 {
        return None;
    }
    let reader = ByteReader::new(body);
    (0..body.len() / size)
        .map(|i| {
            let at = i * size;
            Some(TextToken {
                position: reader.u32_at(at)?,
                kind: match reader.i16_at(at + 4)? {
                    0 => TokenKind::Footnote,
                    1 => TokenKind::Graphic,
                    2 => TokenKind::PageNumber,
                    3 => TokenKind::Field,
                    other => TokenKind::Unknown(other),
                },
                zone_id: reader.u16_at(at + 8)?,
            })
        })
        .collect()
}

/// A struct block: count, …, record size, header size; generation 1 has none.
fn parse_sections(reader: &ByteReader, offset: usize, generation: Generation) -> Option<Vec<TextSection>> {
    if generation == Generation::ClarisWorks1 {
        return None;
    }
    let block = read_block(reader, offset)?;
    if block.body.is_empty() {
        return Some(vec![]);
    }
    let body = ByteReader::new(block.body);
    let count = usize::from(body.u16_at(0)?);
    let record_size = usize::from(body.u16_at(6)?);
    let header_size = usize::from(body.u16_at(8)?);
    let old = generation == Generation::ClarisWorks2To3;
    let size_ok = if old {
        record_size >= SECTION_RECORD_MIN_OLD
    } else {
        record_size == SECTION_RECORD_SIZE_V4
    };
    if !size_ok || 12 + header_size + count.checked_mul(record_size)? != block.body.len() {
        return None;
    }
    (0..count)
        .map(|i| parse_section(&body, 12 + header_size + i * record_size, record_size))
        .collect()
}

/// Generation 2–3 records may be shorter; their header/footer ids are then unknown.
fn parse_section(body: &ByteReader, at: usize, record_size: usize) -> Option<TextSection> {
    let mut header_footer = [0u16; 4];
    if record_size >= section::HEADER_FOOTER + 16 {
        for (i, id) in header_footer.iter_mut().enumerate() {
            let raw = body.i32_at(at + section::HEADER_FOOTER + 4 * i)?;
            *id = u16::try_from(raw).unwrap_or(0);
        }
    }
    Some(TextSection {
        position: body.u32_at(at)?,
        first_page: body.i16_at(at + section::FIRST_PAGE)?,
        columns: body.u16_at(at + section::COLUMNS)?,
        has_title_page: body.u16_at(at + section::TITLE_PAGE)? & 1 != 0,
        continuous_header_footer: body.u16_at(at + section::CONTINUOUS)? & 0x100 != 0,
        header_footer,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_tokens_and_section_columns() {
        let mut token = vec![0, 0, 0, 5, 0, 1, 0, 0, 0, 9];
        token.resize(32, 0);
        let flow_tokens = parse_tokens(&token, Generation::ClarisWorks5).unwrap();
        assert_eq!(flow_tokens[0].kind, TokenKind::Graphic);
        assert_eq!((flow_tokens[0].position, flow_tokens[0].zone_id), (5, 9));
        assert!(parse_tokens(&token[..31], Generation::ClarisWorks5).is_none());

        let mut section = vec![0, 0, 0, 0x5a, 0, 1, 0xff, 0xff, 0, 0, 0, 0x4e, 0, 0, 0, 1];
        section.resize(4 + 12 + 0x4e, 0);
        let record = 4 + 12;
        section[record + 12..record + 14].copy_from_slice(&[0, 2]);
        section[record + 70..record + 74].copy_from_slice(&[0, 0, 0, 7]);
        let reader = ByteReader::new(&section);
        let sections = parse_sections(&reader, 0, Generation::ClarisWorks5).unwrap();
        assert_eq!(
            (sections[0].columns, sections[0].header_footer),
            (2, [0, 0, 7, 0])
        );
        assert_eq!(parse_sections(&reader, 0, Generation::ClarisWorks1), None);
    }
}
