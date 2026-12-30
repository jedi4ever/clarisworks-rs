//! Pictures stored in database records (multimedia fields): the `DataPict` zone of
//! ClarisWorks 5 and AppleWorks 6, right after the document header. libmwaw
//! `ClarisWksGraph::readDatabasePictZone` reads it; layout in `docs/format/database.md`
//! ("Record pictures").
//!
//! The zone is cut in 512-byte blocks counted from its first block boundary `B`: there, two
//! 16-byte list headers, then a list header with the entry count *N* (16 bytes), then *N*
//! entries of 28 bytes: data size u32, eight words, first and last block u32 (blocks from
//! `B`). An entry's data starts at `B` + 512 · first block: a 32-bit length and a PICT (or a
//! `QTIM` record). Public corpus: 2 files, 7 entries, all PICT; 4 of them are version-1
//! pictures padded past their size word, which the file-wide picture scan does not accept.

use super::{parse_picture, parse_quicktime_record, Frame, Picture, PictureFormat, PictureKind};
use crate::byte_reader::ByteReader;
use crate::Generation;

const BLOCK: usize = 0x200;
const LIST_HEADER: [u8; 12] = [0, 0, 0, 0x0c, 0, 0, 0xff, 0xff, 0, 0, 0, 8];
const ENTRY: usize = 28;
/// Most entries read (the corpus has 5 at most).
const MAX_ENTRIES: usize = 4096;

/// The record pictures by entry, in stored order (`None` for an entry that does not
/// validate); empty when the file has no such zone. Only the first 64 KiB are searched:
/// the zone follows the document header.
#[must_use]
pub fn find_record_pictures(
    reader: &ByteReader,
    file_len: usize,
    generation: Generation,
) -> Vec<Option<Picture>> {
    if !matches!(generation, Generation::ClarisWorks5 | Generation::AppleWorks6) {
        return Vec::new();
    }
    let limit = file_len.min(0x10000);
    (BLOCK..limit)
        .step_by(BLOCK)
        .find_map(|base| read_zone(reader, base, file_len))
        .unwrap_or_default()
}

fn read_zone(reader: &ByteReader, base: usize, file_len: usize) -> Option<Vec<Option<Picture>>> {
    let header_ok = |at: usize| reader.slice(at, LIST_HEADER.len()) == Some(&LIST_HEADER[..]);
    if !header_ok(base) || !header_ok(base + 16) {
        return None;
    }
    let count = usize::from(reader.u16_at(base + 36)?);
    if count == 0 || count > MAX_ENTRIES || reader.u16_at(base + 38)? != 0xffff {
        return None;
    }
    let entries = (0..count)
        .map(|i| read_entry(reader, base, base + 48 + i * ENTRY, file_len))
        .collect();
    Some(entries)
}

fn read_entry(reader: &ByteReader, base: usize, at: usize, file_len: usize) -> Option<Picture> {
    let size = reader.u32_at(at)? as usize;
    let first = reader.u32_at(at + 20)? as usize;
    let last = reader.u32_at(at + 24)? as usize;
    let blocks = last.checked_sub(first)?.checked_add(1)?;
    if first == 0 || size == 0 || size > blocks.checked_mul(BLOCK)? {
        return None;
    }
    let data = base.checked_add(first.checked_mul(BLOCK)?)?;
    if data.checked_add(size)? > file_len {
        return None;
    }
    if reader.slice(data, 4) == Some(b"QTIM") {
        return parse_quicktime_record(reader, data);
    }
    parse_picture(reader, data).or_else(|| parse_padded_v1(reader, data, size))
}

/// A version-1 PICT whose stored length is longer than its own size word (padding): the
/// picture is the first size-word bytes, which must end with the `ff` end opcode.
fn parse_padded_v1(reader: &ByteReader, at: usize, entry_size: usize) -> Option<Picture> {
    let len = reader.u32_at(at)? as usize;
    if len + 4 > entry_size {
        return None;
    }
    let data = reader.slice(at + 4, len)?;
    let size_word = usize::from(u16::from_be_bytes([*data.first()?, *data.get(1)?]));
    let pict = data.get(..size_word)?;
    if size_word < 13 || pict.get(10..12)? != [0x11, 0x01] || pict.last() != Some(&0xff) {
        return None;
    }
    let word = |i: usize| Some(i16::from_be_bytes([*pict.get(i)?, *pict.get(i + 1)?]));
    let frame = Frame {
        top: word(2)?,
        left: word(4)?,
        bottom: word(6)?,
        right: word(8)?,
    };
    if frame.bottom <= frame.top || frame.right <= frame.left {
        return None;
    }
    Some(Picture {
        offset: at + 4,
        kind: PictureKind::Embedded,
        format: PictureFormat::Pict,
        version: 1,
        frame,
        quicktime: None,
        data: pict.to_vec(),
    })
}

/// Adds the record pictures the file-wide scan missed to `pictures` (kept in file order) and
/// returns each entry's picture offset.
pub fn add_record_pictures(
    pictures: &mut Vec<Picture>,
    reader: &ByteReader,
    file_len: usize,
    generation: Generation,
) -> Vec<Option<usize>> {
    let found = find_record_pictures(reader, file_len, generation);
    let offsets = found.iter().map(|p| p.as_ref().map(|p| p.offset)).collect();
    for picture in found.into_iter().flatten() {
        if let Err(at) = pictures.binary_search_by_key(&picture.offset, |p| p.offset) {
            pictures.insert(at, picture);
        }
    }
    offsets
}

/// The index into `pictures` of each entry offset.
#[must_use]
pub fn record_picture_indexes(pictures: &[Picture], offsets: &[Option<usize>]) -> Vec<Option<usize>> {
    offsets
        .iter()
        .map(|offset| offset.and_then(|o| pictures.binary_search_by_key(&o, |p| p.offset).ok()))
        .collect()
}

#[cfg(test)]
#[path = "record_pictures_test.rs"]
mod tests;
