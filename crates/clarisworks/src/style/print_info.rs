//! The Mac print record (`TPrint`) stored in the document header area.
//!
//! Stored as a zero word, a size word (at least 0x78) and the record:
//! version i16, device i16, vertical and horizontal resolution i16, the
//! printable page rectangle, then the paper rectangle (relative to the
//! page's top left, so usually negative top/left). Sources: Inside
//! Macintosh (Printing Manager, `TPrint`); libmwaw
//! `ClarisWksDocument::readPrintInfo`.
//!
//! Its position depends on structures before it, so it is found by
//! scanning: a candidate must hold sane rectangles and be followed by a
//! chain of length-prefixed blocks that ends exactly at the `DocInfo`.
//! Corpus: exactly one candidate in every file, at the offset libmwaw reads.

use crate::byte_reader::ByteReader;
use crate::Frame;
use serde::Serialize;

/// The fields of the print record a layout needs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct PrintRecord {
    /// Vertical printer resolution.
    pub vertical_dpi: i16,
    /// Horizontal printer resolution.
    pub horizontal_dpi: i16,
    /// Printable area, in printer dots, origin at its own top left.
    pub page: Frame,
    /// The sheet of paper, in the same coordinates as `page`.
    pub paper: Frame,
    /// The physical sheet (height, width in 1/120 inch) from the style record after
    /// `rPaper` (`TPrStl`: `wDev`, `iPageV`, `iPageH`), read for `LaserWriter 8` records
    /// (`wDev` 0x0367) only; a reduced or enlarged page has a larger or smaller `paper`
    /// on this sheet ([`PrintRecord::print_scale`]).
    pub sheet: Option<(i16, i16)>,
}

/// `wDev` of `LaserWriter 8` print records (Inside Macintosh `TPrStl`; corpus: all 13 public
/// teacurran `alice_N%` records).
const LASERWRITER_8: i16 = 0x0367;

/// A validated print record and where its size word starts.
#[derive(Debug, Clone, Copy)]
pub struct FoundPrintRecord {
    pub offset: usize,
    pub record: PrintRecord,
}

const MIN_SIZE: usize = 0x78;
/// Blocks between the print record and the `DocInfo` (v2 has up to 8).
const MAX_BLOCKS: usize = 10;

/// Scans `[from, doc_info)` for the print record.
pub fn find_print_record(reader: &ByteReader, from: usize, doc_info: usize) -> Option<FoundPrintRecord> {
    (from..doc_info).find_map(|offset| {
        let record = read_print_record(reader, offset, doc_info)?;
        Some(FoundPrintRecord { offset, record })
    })
}

fn read_print_record(reader: &ByteReader, offset: usize, doc_info: usize) -> Option<PrintRecord> {
    if reader.u16_at(offset)? != 0 {
        return None;
    }
    let size = usize::from(reader.u16_at(offset + 2)?);
    let end = offset + 4 + size;
    if size < MIN_SIZE || end > doc_info {
        return None;
    }
    let body = offset + 4;
    let page = frame(reader, body + 8)?;
    let paper = frame(reader, body + 16)?;
    let page_ok = page.top == 0 && page.left == 0 && page.bottom > 0 && page.right > 0;
    let paper_ok =
        paper.top <= 0 && paper.left <= 0 && paper.bottom >= page.bottom && paper.right >= page.right;
    if !page_ok || !paper_ok || !blocks_reach(reader, end, doc_info) {
        return None;
    }
    Some(PrintRecord {
        vertical_dpi: i16_at(reader, body + 4)?,
        horizontal_dpi: i16_at(reader, body + 6)?,
        page,
        paper,
        sheet: (i16_at(reader, body + 24)? == LASERWRITER_8)
            .then(|| Some((i16_at(reader, body + 26)?, i16_at(reader, body + 28)?)))
            .flatten(),
    })
}

/// Do length-prefixed blocks starting at `from` end exactly at `target`?
fn blocks_reach(reader: &ByteReader, from: usize, target: usize) -> bool {
    let mut at = from;
    for _ in 0..=MAX_BLOCKS {
        if at == target {
            return true;
        }
        match reader.u32_at(at) {
            Some(len) if at + 4 + len as usize <= target => at += 4 + len as usize,
            _ => return false,
        }
    }
    false
}

fn frame(reader: &ByteReader, at: usize) -> Option<Frame> {
    Some(Frame {
        top: i16_at(reader, at)?,
        left: i16_at(reader, at + 2)?,
        bottom: i16_at(reader, at + 4)?,
        right: i16_at(reader, at + 6)?,
    })
}

fn i16_at(reader: &ByteReader, at: usize) -> Option<i16> {
    reader.u16_at(at).map(|v| i16::from_be_bytes(v.to_be_bytes()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record_then_blocks(blocks: &[u32]) -> Vec<u8> {
        let mut out = vec![0xaa, 0xbb, 0, 0, 0, 0x78];
        for v in [3u16, 0, 72, 72, 0, 0, 559, 384, 0xffee, 0xffee, 577, 402] {
            out.extend_from_slice(&v.to_be_bytes());
        }
        out.resize(6 + 0x78, 0);
        for len in blocks {
            out.extend_from_slice(&len.to_be_bytes());
            out.extend_from_slice(&vec![0; *len as usize]);
        }
        out
    }

    #[test]
    fn finds_the_record_followed_by_blocks_up_to_the_doc_info() {
        let bytes = record_then_blocks(&[0, 6, 0]);
        let found = find_print_record(&ByteReader::new(&bytes), 0, bytes.len()).unwrap();
        assert_eq!(found.offset, 2);
        assert_eq!((found.record.paper.top, found.record.paper.right), (-18, 402));
        assert_eq!(found.record.horizontal_dpi, 72);
    }

    #[test]
    fn needs_the_block_chain_to_land_on_the_doc_info() {
        let bytes = record_then_blocks(&[0, 6, 0]);
        let reader = ByteReader::new(&bytes);
        assert!(find_print_record(&reader, 0, bytes.len() - 1).is_none());
        for len in 0..6 + 0x78 {
            assert!(find_print_record(&ByteReader::new(&bytes[..len]), 0, len).is_none());
        }
    }
}
