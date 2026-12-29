//! The colour-map block after a bitmap zone.

use crate::byte_reader::ByteReader;

/// Block body before the entries: an unknown word and the highest index.
const MAP_HEADER: usize = 8;
/// Index word plus red, green, blue words.
const ENTRY_SIZE: usize = 8;

/// Reads the colour map whose length word is at `offset`. Returns the
/// palette (8-bit RGB, empty for a zero-length block) and the offset of the
/// next block (the pixel data).
pub fn parse_color_map(reader: &ByteReader, offset: usize) -> Option<(Vec<[u8; 3]>, usize)> {
    let len = reader.u32_at(offset)? as usize;
    let body = offset.checked_add(4)?;
    let next = body.checked_add(len)?;
    reader.slice(body, len)?;
    if len == 0 {
        return Some((Vec::new(), next));
    }
    let highest = reader.u32_at(body.checked_add(4)?)? as usize;
    let count = highest.checked_add(1)?;
    if len != count.checked_mul(ENTRY_SIZE)?.checked_add(MAP_HEADER)? {
        return None;
    }
    let mut palette = Vec::with_capacity(count);
    for index in 0..count {
        let entry = body + MAP_HEADER + index * ENTRY_SIZE;
        if usize::from(reader.u16_at(entry)?) != index {
            return None;
        }
        // 16-bit channels; the high byte is the 8-bit value.
        let channel = |n: usize| reader.u8_at(entry + 2 + 2 * n);
        palette.push([channel(0)?, channel(1)?, channel(2)?]);
    }
    Some((palette, next))
}
