//! Embedded QuickDraw pictures (PICT) and the saved preview.
//!
//! A picture is stored as a 32-bit length followed by the PICT data; the
//! preview sits in the `SNAP` entry as a zero byte, length and PICT.
//! QuickTime picture objects store a `QTIM` record instead
//! ([`quicktime`]). Layout: `docs/format/pictures.md`.

mod jpeg_frame;
mod opcodes;
mod pict_text;
mod pict_walk;
mod quicktime;
mod record_pictures;

use crate::byte_reader::ByteReader;
pub use pict_text::{pict_text, PictText, PictTextRun};
pub use quicktime::QuickTimeImage;
use quicktime::{parse_qtim_record, pict_quicktime_image};
pub use record_pictures::{add_record_pictures, record_picture_indexes};
use serde::Serialize;

/// How a picture's data is stored.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum PictureFormat {
    /// QuickDraw PICT data (it may hold a QuickTime image, see `Picture::quicktime`).
    Pict,
    /// A `QTIM` record of a QuickTime picture object: `data` is the whole record.
    QuickTimeRecord,
}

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
    /// Top edge.
    pub top: i16,
    /// Left edge.
    pub left: i16,
    /// Bottom edge.
    pub bottom: i16,
    /// Right edge.
    pub right: i16,
}

/// One picture, with its PICT data (without the 512-byte file header) or
/// its `QTIM` record.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Picture {
    /// File offset of the PICT data, or of the `QTIM` tag of a record.
    pub offset: usize,
    /// Embedded picture or the saved preview.
    pub kind: PictureKind,
    /// How the data is encoded (PICT, QuickTime record, …).
    pub format: PictureFormat,
    /// PICT version: 1 (black and white QuickDraw) or 2 (Color QuickDraw); 0 for a `QTIM` record.
    pub version: u8,
    /// The PICT frame; for a `QTIM` record, the image size at the origin.
    pub frame: Frame,
    /// The QuickTime image the picture holds (a `$8200` opcode or a `QTIM` record).
    pub quicktime: Option<QuickTimeImage>,
    /// The picture data: PICT without the 512-byte file header, or the `QTIM` record.
    #[serde(skip)]
    pub data: Vec<u8>,
}

impl Picture {
    /// Frame width in points.
    #[must_use]
    pub fn width(&self) -> i32 {
        i32::from(self.frame.right) - i32::from(self.frame.left)
    }

    /// Frame height in points.
    #[must_use]
    pub fn height(&self) -> i32 {
        i32::from(self.frame.bottom) - i32::from(self.frame.top)
    }

    /// The stored bytes of the QuickTime image (JPEG, TIFF, pixels …), if any.
    #[must_use]
    pub fn quicktime_payload(&self) -> Option<&[u8]> {
        self.data.get(self.quicktime.as_ref()?.payload.clone())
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
        match parse_picture(reader, offset).or_else(|| parse_quicktime_record(reader, offset)) {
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
        format: PictureFormat::Pict,
        version,
        frame,
        quicktime: pict_quicktime_image(data),
        data: data.to_vec(),
    })
}

/// Tries to read a `QTIM` record (QuickTime picture object data) at `offset`.
pub fn parse_quicktime_record(reader: &ByteReader, offset: usize) -> Option<Picture> {
    let (image, len) = parse_qtim_record(reader, offset)?;
    let side = |v: u32| i16::try_from(v).unwrap_or(i16::MAX);
    Some(Picture {
        offset,
        kind: PictureKind::Embedded,
        format: PictureFormat::QuickTimeRecord,
        version: 0,
        frame: Frame {
            top: 0,
            left: 0,
            bottom: side(image.height),
            right: side(image.width),
        },
        data: reader.slice(offset, len)?.to_vec(),
        quicktime: Some(image),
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
