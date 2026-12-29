//! Embedded QuickDraw pictures (PICT) and the saved preview.
//!
//! A picture is stored as a 32-bit length followed by the PICT data; the
//! preview sits in the `SNAP` entry as a zero byte, length and PICT.
//! Layout: `docs/format/pictures.md`.

use crate::byte_reader::ByteReader;
use serde::Serialize;

/// Where a picture comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum PictureKind {
    /// Placed in the document (drawing object, inline graphic, logo).
    Embedded,
    /// The thumbnail the application saved for the Finder/Open dialog.
    Preview,
}

/// QuickDraw rectangle in points: top, left, bottom, right.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Frame {
    pub top: i16,
    pub left: i16,
    pub bottom: i16,
    pub right: i16,
}

/// One picture, with its PICT data (without the 512-byte file header).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Picture {
    /// File offset of the PICT data.
    pub offset: usize,
    pub kind: PictureKind,
    /// PICT version: 1 (black and white QuickDraw) or 2 (Color QuickDraw).
    pub version: u8,
    pub frame: Frame,
    #[serde(skip)]
    pub data: Vec<u8>,
}

impl Picture {
    #[must_use]
    pub fn width(&self) -> i32 {
        i32::from(self.frame.right) - i32::from(self.frame.left)
    }

    #[must_use]
    pub fn height(&self) -> i32 {
        i32::from(self.frame.bottom) - i32::from(self.frame.top)
    }
}

const VERSION_1: [u8; 2] = [0x11, 0x01];
/// Version opcode, version 2, and the `0c00` header opcode.
const VERSION_2: [u8; 6] = [0x00, 0x11, 0x02, 0xff, 0x0c, 0x00];
/// Size word, frame rectangle and the shortest version marker.
const MIN_PICTURE_LEN: usize = 2 + 8 + 2 + 1;

/// Every picture in the file, in file order. Offsets inside an accepted
/// picture are not searched again, so picture data never yields nested hits.
pub fn find_pictures(reader: &ByteReader, file_len: usize) -> Vec<Picture> {
    let mut pictures = Vec::new();
    let mut offset = 0;
    while offset + 4 + MIN_PICTURE_LEN <= file_len {
        match parse_picture(reader, offset) {
            Some(picture) => {
                offset = picture.offset + picture.data.len();
                pictures.push(picture);
            }
            None => offset += 1,
        }
    }
    pictures
}

/// Tries to read a length-prefixed picture whose length word starts at `offset`.
pub fn parse_picture(reader: &ByteReader, offset: usize) -> Option<Picture> {
    let len = reader.u32_at(offset)? as usize;
    let start = offset.checked_add(4)?;
    let data = reader.slice(start, len)?;
    if len < MIN_PICTURE_LEN {
        return None;
    }
    let version = picture_version(data)?;
    let frame = Frame {
        top: read_i16(data, 2)?,
        left: read_i16(data, 4)?,
        bottom: read_i16(data, 6)?,
        right: read_i16(data, 8)?,
    };
    if frame.bottom <= frame.top || frame.right <= frame.left {
        return None;
    }
    let kind = if is_preview(reader, offset, len) {
        PictureKind::Preview
    } else {
        PictureKind::Embedded
    };
    Some(Picture {
        offset: start,
        kind,
        version,
        frame,
        data: data.to_vec(),
    })
}

/// Checks the version marker after the frame.
///
/// Version 1 is weakly marked (two bytes), so it must also carry a size word
/// equal to the stored length and end with the `ff` end opcode. Version 2 has
/// a six-byte header; its size word is often stale (corpus) and pictures may
/// carry padding or trailing bytes after `00ff`, so neither is required.
fn picture_version(data: &[u8]) -> Option<u8> {
    let marker = &data[10..];
    let size_word = usize::from(u16::from_be_bytes([data[0], data[1]]));
    if marker.starts_with(&VERSION_2) {
        Some(2)
    } else if marker.starts_with(&VERSION_1) && size_word == data.len() && data.ends_with(&[0xff]) {
        Some(1)
    } else {
        None
    }
}

/// A preview is wrapped as: entry length (picture + 5), zero byte, picture length.
fn is_preview(reader: &ByteReader, offset: usize, len: usize) -> bool {
    let Some(entry) = offset.checked_sub(5) else {
        return false;
    };
    reader.u8_at(offset - 1) == Some(0) && reader.u32_at(entry).map(|v| v as usize) == Some(len + 5)
}

fn read_i16(data: &[u8], at: usize) -> Option<i16> {
    Some(i16::from_be_bytes([*data.get(at)?, *data.get(at + 1)?]))
}
