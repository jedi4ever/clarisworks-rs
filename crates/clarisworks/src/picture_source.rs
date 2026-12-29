//! The source rectangle of an extended version 2 PICT header.
//!
//! An extended header (version word `fffe` after the `0c00` header opcode) stores the
//! picture's native resolution and its source rectangle in that resolution; the drawing
//! opcodes use those native coordinates, while the frame at bytes 2–9 is the size at
//! 72 dpi (Inside Macintosh: Imaging With QuickDraw, A-22 "`HeaderOp`"). Layout:
//! `docs/format/pictures.md`.

use crate::picture::Frame;
use std::borrow::Cow;

/// Version word of an extended version 2 header (`-2`).
const EXTENDED: [u8; 2] = [0xff, 0xfe];
/// The `0011 02ff 0c00` marker after the frame.
const VERSION_2: [u8; 6] = [0x00, 0x11, 0x02, 0xff, 0x0c, 0x00];
/// Offset of the version word (after size word, frame and marker).
const VERSION_WORD: usize = 16;
/// Offset of the source rectangle: version, reserved, horizontal and vertical resolution.
const SOURCE_RECT: usize = VERSION_WORD + 2 + 2 + 4 + 4;

/// The source rectangle of an extended version 2 header, when it has a positive size.
#[must_use]
pub fn source_frame(data: &[u8]) -> Option<Frame> {
    if data.get(10..16)? != VERSION_2 || data.get(VERSION_WORD..VERSION_WORD + 2)? != EXTENDED {
        return None;
    }
    let word = |at: usize| Some(i16::from_be_bytes([*data.get(at)?, *data.get(at + 1)?]));
    let frame = Frame {
        top: word(SOURCE_RECT)?,
        left: word(SOURCE_RECT + 2)?,
        bottom: word(SOURCE_RECT + 4)?,
        right: word(SOURCE_RECT + 6)?,
    };
    (frame.bottom > frame.top && frame.right > frame.left).then_some(frame)
}

/// The picture data with its frame replaced by the header's source rectangle, so a
/// decoder that draws onto the frame shows the whole picture at its native resolution
/// (instead of the top-left part at 72 dpi). Unchanged when there is no source rectangle,
/// it is the frame already, or it holds more than `max_pixels`.
#[must_use]
pub fn at_source_resolution(data: &[u8], max_pixels: u64) -> Cow<'_, [u8]> {
    let Some(source) = source_frame(data) else {
        return Cow::Borrowed(data);
    };
    let width = u64::from((i32::from(source.right) - i32::from(source.left)).unsigned_abs());
    let height = u64::from((i32::from(source.bottom) - i32::from(source.top)).unsigned_abs());
    let frame = &data[2..10];
    let replacement = &data[SOURCE_RECT..SOURCE_RECT + 8];
    if frame == replacement || width.saturating_mul(height) > max_pixels {
        return Cow::Borrowed(data);
    }
    let mut patched = data.to_vec();
    patched[2..10].copy_from_slice(replacement);
    Cow::Owned(patched)
}

#[cfg(test)]
#[path = "picture_source_test.rs"]
mod tests;
