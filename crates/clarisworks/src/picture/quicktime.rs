//! QuickTime images: the `QTIM` record of QuickTime picture objects and the
//! `$8200` (`CompressedQuickTime`) opcode of version 2 PICTs. The image data
//! (JPEG, TIFF, raw pixels …) is kept as stored; decoding is left to callers.
//! Layout and sources: `docs/format/pictures.md`, "QuickTime images".

use super::jpeg_frame::jpeg_size;
use super::opcodes::header_opcode_end;
use crate::byte_reader::ByteReader;
use serde::Serialize;
use std::ops::Range;

/// A QuickTime image inside a [`crate::Picture`]'s data.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct QuickTimeImage {
    /// The four-character codec type, e.g. `"jpeg"`, `"JPG "`, `"tiff"`, `"raw "`.
    pub codec: String,
    /// Width in pixels (image description, or the JPEG frame header for `QTIM`).
    pub width: u32,
    /// Height in pixels (as `width`).
    pub height: u32,
    /// Bits per pixel from the image description (`None` for `QTIM` records).
    pub depth: Option<u16>,
    /// Where the compressed image data sits in `Picture::data`.
    pub payload: Range<usize>,
}

impl QuickTimeImage {
    /// The data is a JPEG stream (codec `'jpeg'`, or `'JPG '` in `QTIM` records).
    #[must_use]
    pub fn is_jpeg(&self) -> bool {
        matches!(self.codec.as_str(), "jpeg" | "JPG ")
    }

    /// Pixels the image declares (width × height).
    #[must_use]
    pub fn pixels(&self) -> u64 {
        u64::from(self.width) * u64::from(self.height)
    }
}

/// `QTIM`, two words, codec, 32-bit length: 16 bytes before the image data.
pub const QTIM_HEADER: usize = 16;
const QTIM_TAG: &[u8; 4] = b"QTIM";

/// A `QTIM` record starting at `offset`: its image (payload relative to the
/// record start) and the record length. libmwaw `ClarisWksGraph::readQTimeData`
/// and `readNamedPict`: the codec is four characters in `' '..='z'`, the length
/// is not zero and fits in the file.
pub fn parse_qtim_record(reader: &ByteReader, offset: usize) -> Option<(QuickTimeImage, usize)> {
    if reader.slice(offset, 4)? != QTIM_TAG {
        return None;
    }
    let codec = reader.slice(offset.checked_add(8)?, 4)?;
    if !codec.iter().all(|&c| (b' '..=b'z').contains(&c)) {
        return None;
    }
    let len = reader.u32_at(offset + 12)? as usize;
    let payload = reader.slice(offset + QTIM_HEADER, len)?;
    if len == 0 {
        return None;
    }
    let codec = String::from_utf8_lossy(codec).into_owned();
    let jpeg = matches!(codec.as_str(), "jpeg" | "JPG ");
    let (width, height) = if jpeg { jpeg_size(payload)? } else { (0, 0) };
    let image = QuickTimeImage {
        codec,
        width: u32::from(width),
        height: u32::from(height),
        depth: None,
        payload: QTIM_HEADER..QTIM_HEADER + len,
    };
    Some((image, QTIM_HEADER + len))
}

/// Offsets inside the `$8200` data (after its 32-bit length): Inside
/// Macintosh: QuickTime, ch. 3 `CompressedQuickTime`; checked on the private set.
const MATTE_SIZE: usize = 38;
const MASK_SIZE: usize = 64;
const FIXED_PART: usize = 68;
/// Image description: size, codec, width, height, data size, depth.
const DESCRIPTION_MIN: usize = 86;

/// The image of a version 2 PICT whose header opcodes lead to a `$8200`
/// opcode; `None` for every other picture.
pub fn pict_quicktime_image(pict: &[u8]) -> Option<QuickTimeImage> {
    let reader = ByteReader::new(pict);
    let opcode_data = header_opcode_end(pict, 0x8200)?;
    let len = reader.u32_at(opcode_data)? as usize;
    let body = opcode_data + 4;
    let body_bytes = reader.slice(body, len)?;
    let fields = ByteReader::new(body_bytes);
    let matte = fields.u32_at(MATTE_SIZE)? as usize;
    let mask = fields.u32_at(MASK_SIZE)? as usize;
    let description = FIXED_PART.checked_add(matte)?.checked_add(mask)?;
    let size = fields.u32_at(description)? as usize;
    let codec = fields.slice(description + 4, 4)?;
    if size < DESCRIPTION_MIN || !codec.iter().all(|&c| (b' '..=b'~').contains(&c)) {
        return None;
    }
    let data_size = fields.u32_at(description + 44)? as usize;
    let start = description.checked_add(size)?;
    fields.slice(start, data_size)?;
    Some(QuickTimeImage {
        codec: String::from_utf8_lossy(codec).into_owned(),
        width: u32::from(fields.u16_at(description + 32)?),
        height: u32::from(fields.u16_at(description + 34)?),
        depth: Some(fields.u16_at(description + 82)?),
        payload: body + start..body + start + data_size,
    })
}
