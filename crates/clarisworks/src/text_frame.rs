//! Text DSET zones ("text frames"): the body text, headers, footers,
//! footnotes and text boxes. Layout: `docs/format/text-frames.md`.

use crate::byte_reader::ByteReader;
use crate::char_run::{parse_runs, CharRun};
use crate::text_blocks::{parse_descriptors, read_blocks};
use crate::text_flow::{parse_text_flow, TextFlow};
use crate::{FramePosition, Generation};
use serde::Serialize;

/// One text frame and its character runs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TextFrame {
    /// File offset of the `DSET` tag.
    pub offset: usize,
    pub zone_id: u16,
    pub position: FramePosition,
    /// Raw text bytes in the document's (unstored) encoding, final NUL removed.
    pub text: Vec<u8>,
    pub runs: Vec<CharRun>,
    /// Tokens and sections (used to decide how the frame is placed).
    pub flow: TextFlow,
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
/// Paragraph runs, character runs, tokens, chunk descriptors.
const BLOCKS_BEFORE_CHUNKS: usize = 4;

/// Tries to read a text frame at `offset`; `None` if anything fails to validate.
pub fn parse_text_frame(reader: &ByteReader, offset: usize, generation: Generation) -> Option<TextFrame> {
    let at = |field: usize| offset.checked_add(field);
    let size = reader.u32_at(at(field::SIZE)?)? as usize;
    if size < field::MIN_SIZE || reader.u8_at(at(field::ZONE_KIND)?)? != ZONE_KIND_TEXT {
        return None;
    }
    let zone_end = at(8)?.checked_add(size)?;
    reader.slice(offset, zone_end - offset)?;
    let zone_id = reader.u16_at(at(field::ZONE_ID)?)?;
    let char_count = reader.u32_at(at(field::CHAR_COUNT)?)? as usize;
    let chunk_count = usize::from(reader.u16_at(at(field::CHUNK_COUNT)?)?);

    let blocks = read_blocks(reader, zone_end, BLOCKS_BEFORE_CHUNKS + chunk_count)?;
    // libmwaw keeps the text when the run block does not decode (corpus: 12 index files).
    let runs = parse_runs(blocks[1].body, generation).unwrap_or_default();
    let descriptors = parse_descriptors(blocks[3].body, chunk_count)?;
    let mut text = Vec::with_capacity(char_count + 1);
    for (descriptor, chunk) in descriptors.iter().zip(&blocks[BLOCKS_BEFORE_CHUNKS..]) {
        if chunk.body.len() != usize::from(descriptor.length) {
            return None;
        }
        text.extend_from_slice(chunk.body);
    }
    strip_final_nul(&mut text, char_count)?;
    let after_chunks = blocks.last()?.next;
    Some(TextFrame {
        flow: parse_text_flow(reader, &blocks[2], after_chunks, generation),
        offset,
        zone_id,
        position: FramePosition::from_text_type(reader.u8_at(at(field::TEXT_TYPE)?)?, zone_id),
        text,
        runs,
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
