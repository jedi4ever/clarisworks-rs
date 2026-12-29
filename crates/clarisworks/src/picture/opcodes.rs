//! Walks the opcodes at the start of a version 2 PICT, as far as the few
//! opcodes AppleWorks 6 writes before a QuickTime image (Inside Macintosh:
//! Imaging With QuickDraw, appendix A, "Picture Opcodes"). Any other opcode
//! ends the walk: its data length is not known here.

use crate::byte_reader::ByteReader;

/// Size word, frame, version opcode and version (`0011 02ff`), header opcode
/// `0c00` and its 24 bytes.
const FIRST_OPCODE: usize = 2 + 8 + 4 + 2 + 24;
/// More header opcodes than any picture in the private set uses (4).
const MAX_OPCODES: usize = 32;
const VERSION_2: [u8; 6] = [0x00, 0x11, 0x02, 0xff, 0x0c, 0x00];

/// Offset of the data of opcode `target` when it follows only known
/// attribute opcodes; `None` otherwise or in a version 1 picture.
pub fn header_opcode_end(pict: &[u8], target: u16) -> Option<usize> {
    if pict.get(10..16)? != VERSION_2 {
        return None;
    }
    let reader = ByteReader::new(pict);
    let mut at = FIRST_OPCODE;
    for _ in 0..MAX_OPCODES {
        let opcode = reader.u16_at(at)?;
        at += 2;
        if opcode == target {
            return Some(at);
        }
        let data = match opcode {
            // NOP, DefHilite, same-rect fills
            0x0000 | 0x001e | 0x0038..=0x003f => 0,
            // Clip region: its own size word counts itself.
            0x0001 => usize::from(reader.u16_at(at)?),
            // PnMode, ShortComment
            0x0008 | 0x00a0 => 2,
            // PnSize
            0x0007 => 4,
            // RGB colours: RGBFgCol, RGBBkCol, HiliteColor, OpColor
            0x001a | 0x001b | 0x001d | 0x001f => 6,
            // BkPat, PnPat, FillPat, rectangle operations
            0x0002 | 0x0009 | 0x000a | 0x0030..=0x0037 => 8,
            // LongComment: kind, then a sized payload.
            0x00a1 => 4 + usize::from(reader.u16_at(at + 2)?),
            _ => return None,
        };
        at = at.checked_add(data)?;
        at += at % 2; // version 2 opcodes are word-aligned
    }
    None
}
