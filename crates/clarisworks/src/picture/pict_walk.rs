//! Walks every opcode of a version 2 PICT to its end (Inside Macintosh: Imaging With
//! QuickDraw, appendix A, table A-2: each opcode's data length). The pixel-map opcodes
//! (`BitsRect`, `PackBitsRect`, `DirectBitsRect` and their region forms) and any opcode
//! whose length is not known end the walk without a result: the picture is then left to the
//! raster decoder as a whole.

use crate::byte_reader::ByteReader;

/// One opcode: its number and where its data starts and ends in the picture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PictOp {
    /// The opcode.
    pub opcode: u16,
    /// Offset of its first data byte (just after the opcode word).
    pub data: usize,
    /// Its data length in bytes (without the pad byte to the next word).
    pub len: usize,
}

/// Size word, frame, then the version opcode `0011 02ff`.
const VERSION_2: [u8; 4] = [0x00, 0x11, 0x02, 0xff];
const FIRST_OPCODE: usize = 2 + 8 + 4;
const END: u16 = 0x00ff;

/// Every opcode of a version 2 picture up to its end opcode; `None` for version 1, for a
/// picture holding an opcode whose length is not known here, or one that runs past the data.
#[must_use]
pub fn walk_v2(pict: &[u8]) -> Option<Vec<PictOp>> {
    if pict.get(10..14)? != VERSION_2 {
        return None;
    }
    let reader = ByteReader::new(pict);
    let mut at = FIRST_OPCODE;
    let mut ops = Vec::new();
    loop {
        let opcode = reader.u16_at(at)?;
        at += 2;
        if opcode == END {
            return Some(ops);
        }
        let len = data_len(&reader, opcode, at)?;
        let end = at.checked_add(len)?;
        if end > pict.len() {
            return None;
        }
        ops.push(PictOp {
            opcode,
            data: at,
            len,
        });
        at = end + end % 2; // version 2 opcodes are word-aligned
    }
}

/// The data length of `opcode` whose data starts at `at` (table A-2).
fn data_len(reader: &ByteReader, opcode: u16, at: usize) -> Option<usize> {
    let word = |offset: usize| reader.u16_at(at + offset).map(usize::from);
    let byte = |offset: usize| reader.u8_at(at + offset).map(usize::from);
    Some(match opcode {
        0x0000
        | 0x0017..=0x0019
        | 0x001c
        | 0x001e
        | 0x0038..=0x003f
        | 0x0048..=0x004f
        | 0x0058..=0x005f
        | 0x0078..=0x007f
        | 0x0088..=0x008f
        | 0x00b0..=0x00cf
        | 0x8000..=0x80ff => 0,
        0x0011 | 0x0004 => 1,
        0x0003 | 0x0005 | 0x0008 | 0x000d | 0x0015 | 0x0016 | 0x0023 | 0x00a0 => 2,
        0x0006 | 0x0007 | 0x000b | 0x000c | 0x000e | 0x000f | 0x0021 | 0x0068..=0x006f => 4,
        0x001a | 0x001b | 0x001d | 0x001f | 0x0022 => 6,
        0x0002 | 0x0009 | 0x000a | 0x0010 | 0x0020 | 0x0030..=0x0037 | 0x0040..=0x0047 | 0x0050..=0x0057 => 8,
        0x0060..=0x0067 => 12,
        0x0c00 => 24,
        // Region and polygon: the size word counts itself.
        0x0001 | 0x0070..=0x0077 | 0x0080..=0x0087 => word(0)?,
        // LongText: location, count, text. DHText, DVText: offset, count, text. DHDVText.
        0x0028 => 5 + byte(4)?,
        0x0029 | 0x002a => 2 + byte(1)?,
        0x002b => 3 + byte(2)?,
        // FontName, LineJustify, GlyphState and reserved: a length word, then the data.
        0x0024..=0x0027 | 0x002c..=0x002f | 0x0092..=0x0097 | 0x009c..=0x009f | 0x00a2..=0x00af => {
            2 + word(0)?
        }
        0x00a1 => 4 + word(2)?, // LongComment: kind, size, data
        0x00d0..=0x00fe | 0x8100..=0xffff => 4 + usize::try_from(reader.u32_at(at)?).ok()?,
        0x0100..=0x7fff => usize::from(opcode >> 8) * 2,
        _ => return None, // pixel maps and the rest
    })
}

#[cfg(test)]
#[path = "pict_walk_test.rs"]
pub(super) mod tests;
