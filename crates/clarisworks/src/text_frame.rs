//! Text DSET zones ("text frames"): the body text, headers, footers,
//! footnotes and text boxes. Layout: `docs/format/text-frames.md`.

use crate::byte_reader::ByteReader;
use crate::char_run::{parse_runs, CharRun};
use crate::stored_columns::{parse_stored_columns, StoredColumn};
use crate::style::{parse_paragraph_runs, ParagraphRun};
use crate::text_blocks::{parse_descriptors, read_blocks};
use crate::text_section::{parse_text_sections, TextSection};
use crate::token::{parse_tokens, Token};
use crate::{FramePosition, Generation};
use serde::Serialize;

/// One text frame and its character runs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TextFrame {
    /// File offset of the `DSET` tag.
    pub offset: usize,
    /// The `DSET` zone id (1 = the document body).
    pub zone_id: u16,
    /// Body, header, footer, footnote, text box or table cell.
    pub position: FramePosition,
    /// Made while Options > Frame Links was on: bit 0x04 of the text-type byte (every frame
    /// of a linked chain and some lone frames store it). AppleWorks wraps such a frame round
    /// the wrap objects in front of it, and no other (ADR 0069).
    pub linkable: bool,
    /// Raw text bytes in the document's (unstored) encoding, final NUL removed.
    pub text: Vec<u8>,
    /// Character runs (font, size, face, colour) by start position.
    pub runs: Vec<CharRun>,
    /// Footnote anchors, inline graphics and fields, in block order.
    pub tokens: Vec<Token>,
    /// Paragraph runs; empty when the block does not validate.
    pub paragraphs: Vec<ParagraphRun>,
    /// Sections (columns, header/footer zones); empty when none are stored.
    pub sections: Vec<TextSection>,
    /// The page/column boxes AppleWorks saved, in page order; empty when none validate.
    pub stored_columns: Vec<StoredColumn>,
}

/// Field offsets inside a DSET zone, counted from its tag.
mod field {
    pub const SIZE: usize = 4;
    pub const TEXT_TYPE: usize = 18;
    pub const ZONE_KIND: usize = 20;
    pub const ZONE_ID: usize = 22;
    pub const CHAR_COUNT: usize = 28;
    pub const CHUNK_COUNT: usize = 32;
    /// The smallest zone that holds every field above.
    pub const MIN_SIZE: usize = 30;
}

const ZONE_KIND_TEXT: u8 = 1;
/// Text-type bit of a frame made with Options > Frame Links on (ADR 0069).
const LINKABLE: u8 = 0x04;
/// Paragraph runs, character runs, tokens (then field names, chunk descriptors).
const BLOCKS_BEFORE_DESCRIPTORS: usize = 3;

/// Tries to read a text frame at `offset`; `None` if its blocks or text do
/// not validate. Character runs and tokens that do not validate are dropped
/// and the text kept.
pub fn parse_text_frame(reader: &ByteReader, offset: usize, generation: Generation) -> Option<TextFrame> {
    let at = |field: usize| offset.checked_add(field);
    let size = reader.u32_at(at(field::SIZE)?)? as usize;
    if size < field::MIN_SIZE || reader.u8_at(at(field::ZONE_KIND)?)? != ZONE_KIND_TEXT {
        return None;
    }
    let zone_end = at(8)?.checked_add(size)?;
    reader.slice(offset, zone_end - offset)?;
    let zone_id = reader.u16_at(at(field::ZONE_ID)?)?;
    let text_type = reader.u8_at(at(field::TEXT_TYPE)?)?;
    let char_count = reader.u32_at(at(field::CHAR_COUNT)?)? as usize;
    let chunk_count = usize::from(reader.u16_at(at(field::CHUNK_COUNT)?)?);

    let head = read_blocks(reader, zone_end, BLOCKS_BEFORE_DESCRIPTORS)?;
    // libmwaw still prints text whose runs do not validate: keep it unstyled
    // (corpus: 12 index files).
    let runs = parse_runs(head[1].body, generation).unwrap_or_default();
    let (tokens, after_tokens) = parse_tokens(reader, head[2], generation);
    let tail = read_blocks(reader, after_tokens, 1 + chunk_count)?;
    let descriptors = parse_descriptors(tail[0].body, chunk_count)?;
    // Reserve what the chunks hold, never what the (unchecked) count field says.
    let mut text = Vec::with_capacity(tail[1..].iter().map(|b| b.body.len()).sum());
    for (descriptor, chunk) in descriptors.iter().zip(&tail[1..]) {
        if chunk.body.len() != usize::from(descriptor.length) {
            return None;
        }
        text.extend_from_slice(chunk.body);
    }
    strip_final_nul(&mut text, char_count)?;
    let after_chunks = tail.last()?.next;
    Some(TextFrame {
        sections: parse_text_sections(reader, after_chunks, generation),
        stored_columns: parse_stored_columns(reader, offset, zone_end, generation, char_count),
        offset,
        zone_id,
        position: FramePosition::from_text_type(text_type, zone_id),
        linkable: text_type & LINKABLE != 0,
        text,
        runs,
        tokens,
        paragraphs: parse_paragraph_runs(head[0].body, generation).unwrap_or_default(),
    })
}

/// The joined chunks hold `char_count` bytes plus one terminating NUL.
fn strip_final_nul(text: &mut Vec<u8>, char_count: usize) -> Option<()> {
    if text.len() != char_count.checked_add(1)? || text.last() != Some(&0) {
        return None;
    }
    text.pop();
    Some(())
}
