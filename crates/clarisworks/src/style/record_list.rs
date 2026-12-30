//! The generic record list ClarisWorks uses for many tables (rulers, font
//! names, style definitions): a 32-bit size, then
//!
//! | Offset | Size | Field |
//! |---|---|---|
//! | 0 | 4 | size *n* of what follows |
//! | 4 | 2 | record count |
//! | 6 | 2 | type (usually -1) |
//! | 8 | 2 | unknown |
//! | 10 | 2 | record size |
//! | 12 | 2 | header size *h* |
//! | 14 | 2 | unknown |
//! | 16 | *h* | header (in the STYL zone: the four-byte list tag) |
//!
//! and the records, which end the list. Source: libmwaw
//! `ClarisWksStruct::Struct::readHeader`; layout in `docs/format/styles.md`.

use crate::byte_reader::ByteReader;

/// One validated record list.
#[derive(Debug, Clone)]
pub struct RecordList<'a> {
    /// The list header (the tag, for lists in the STYL zone).
    pub header: &'a [u8],
    pub records: Vec<&'a [u8]>,
}

impl RecordList<'_> {
    /// The four-byte tag that opens the header, if there is one.
    pub fn tag(&self) -> Option<[u8; 4]> {
        self.header.get(..4)?.try_into().ok()
    }
}

/// Size of the fixed fields after the size word.
const FIXED: usize = 12;
/// Record sizes above this are not real lists (libmwaw uses the same bound).
const MAX_RECORD_SIZE: usize = 10_000;

/// Reads the list whose size word starts at `offset`. With `exact`, the
/// size must equal fixed fields + header + records; otherwise it may be
/// larger and the records are taken from the end of the list.
pub fn read_record_list<'a>(reader: &ByteReader<'a>, offset: usize, exact: bool) -> Option<RecordList<'a>> {
    let size = reader.u32_at(offset)? as usize;
    let start = offset.checked_add(4)?;
    let body = reader.slice(start, size)?;
    if size == 0 {
        return Some(RecordList {
            header: &[],
            records: Vec::new(),
        });
    }
    if size < FIXED {
        return None;
    }
    let fields = ByteReader::new(body);
    let count = usize::from(fields.u16_at(0)?);
    let record_size = usize::from(fields.u16_at(6)?);
    let header_size = usize::from(fields.u16_at(8)?);
    if count > 0 && record_size > MAX_RECORD_SIZE {
        return None;
    }
    let records_len = count.checked_mul(record_size)?;
    let expected = FIXED.checked_add(header_size)?.checked_add(records_len)?;
    if expected > size || (exact && expected != size) {
        return None;
    }
    let first = size - records_len;
    let records = (0..count)
        .map(|i| &body[first + i * record_size..first + (i + 1) * record_size])
        .collect();
    Some(RecordList {
        header: &body[FIXED..FIXED + header_size],
        records,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn list(count: u16, record_size: u16, header: &[u8], records: &[u8], padding: usize) -> Vec<u8> {
        let mut body = Vec::new();
        for v in [
            count,
            0xffff,
            0,
            record_size,
            u16::try_from(header.len()).unwrap(),
            2,
        ] {
            body.extend_from_slice(&v.to_be_bytes());
        }
        body.extend_from_slice(header);
        body.extend_from_slice(&vec![0xaa; padding]);
        body.extend_from_slice(records);
        let mut out = u32::try_from(body.len()).unwrap().to_be_bytes().to_vec();
        out.extend_from_slice(&body);
        out
    }

    #[test]
    fn reads_tag_and_records() {
        let bytes = list(2, 3, b"FNTM", b"abcdef", 0);
        let parsed = read_record_list(&ByteReader::new(&bytes), 0, true).unwrap();
        assert_eq!(parsed.tag(), Some(*b"FNTM"));
        assert_eq!(parsed.records, vec![&b"abc"[..], b"def"]);
    }

    #[test]
    fn exact_lists_reject_padding_loose_lists_read_records_from_the_end() {
        let bytes = list(1, 2, b"", b"xy", 3);
        assert!(read_record_list(&ByteReader::new(&bytes), 0, true).is_none());
        let loose = read_record_list(&ByteReader::new(&bytes), 0, false).unwrap();
        assert_eq!(loose.records, vec![&b"xy"[..]]);
    }

    #[test]
    fn an_empty_list_is_just_a_zero_size() {
        let parsed = read_record_list(&ByteReader::new(&[0, 0, 0, 0]), 0, true).unwrap();
        assert!(parsed.records.is_empty() && parsed.tag().is_none());
    }

    #[test]
    fn rejects_counts_that_do_not_fit_and_truncation() {
        let bytes = list(9, 3, b"", b"abc", 0);
        assert!(read_record_list(&ByteReader::new(&bytes), 0, false).is_none());
        // A size shorter than the fixed fields, and records larger than any real list.
        assert!(read_record_list(&ByteReader::new(&[0, 0, 0, 4, 0, 1, 0, 0]), 0, false).is_none());
        let huge = list(1, 10_001, b"", &[0; 10_001], 0);
        assert!(read_record_list(&ByteReader::new(&huge), 0, false).is_none());
        let good = list(1, 3, b"RULR", b"abc", 0);
        for len in 0..good.len() {
            assert!(read_record_list(&ByteReader::new(&good[..len]), 0, false).is_none());
        }
    }
}
