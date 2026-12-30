//! One list of the `MARK` zone: its header, then its marks.
//!
//! List: `MARK`, a word (2), the number of marks, the kind (`Book`, `LURL`, `LDOC`), the
//! plural and singular names (32-byte Pascal strings) and 8 more bytes. Mark: 54 bytes
//! (the id at 16, the name as a Pascal string at 22), the kind data (a 32-bit length then
//! the bytes), then the anchor (a word: 0 none, 2 a text range, 3 an object).

use super::{Mark, MarkAnchor, MarkKind};
use crate::byte_reader::ByteReader;

const LIST_HEADER: usize = 12 + 64 + 8;
const RECORD: usize = 54;
const ID: usize = 16;
const NAME: usize = 22;
/// Longest name: the name field is 32 bytes with its length byte.
const MAX_NAME: usize = 31;
/// Kind data of a link to a bookmark of the same document; the bookmark id is in its
/// last word but one (corpus: all 54 such links of the public set).
const IN_DOCUMENT_LINK: usize = 294;
const LINKED_BOOKMARK: usize = 290;

/// Reads the list at `at` into `marks`; returns where the next list starts, `None` when the
/// list (or one of its marks) does not validate. `base` is the zone's file offset.
pub fn read_list(zone: &ByteReader, at: usize, base: usize, marks: &mut Vec<Mark>) -> Option<usize> {
    if zone.slice(at, 4)? != b"MARK" {
        return None;
    }
    let count = zone.u16_at(at + 6)?;
    let kind: [u8; 4] = zone.slice(at + 8, 4)?.try_into().ok()?;
    if !matches!(&kind, b"Book" | b"LURL" | b"LDOC") {
        return None;
    }
    let mut next = at.checked_add(LIST_HEADER)?;
    zone.slice(at, LIST_HEADER)?;
    for _ in 0..count {
        let (mark, after) = read_mark(zone, next, kind)?;
        marks.push(Mark {
            offset: base + next,
            ..mark
        });
        next = after;
    }
    Some(next)
}

fn read_mark(zone: &ByteReader, at: usize, kind: [u8; 4]) -> Option<(Mark, usize)> {
    zone.slice(at, RECORD)?;
    let id = zone.u16_at(at + ID)?;
    let name_len = usize::from(zone.u8_at(at + NAME)?);
    if name_len > MAX_NAME {
        return None;
    }
    let name = zone.slice(at + NAME + 1, name_len)?.to_vec();
    let data_len = zone.u32_at(at + RECORD)? as usize;
    let data_at = at + RECORD + 4;
    let data = zone.slice(data_at, data_len)?;
    let kind = match &kind {
        b"Book" => MarkKind::Bookmark,
        b"LURL" => MarkKind::Url {
            target: data.to_vec(),
        },
        _ if data_len == IN_DOCUMENT_LINK => MarkKind::DocumentLink {
            bookmark: Some(ByteReader::new(data).u16_at(LINKED_BOOKMARK)?),
        },
        _ => MarkKind::DocumentLink { bookmark: None },
    };
    let (anchor, next) = read_anchor(zone, data_at + data_len)?;
    let mark = Mark {
        offset: at,
        id,
        name,
        kind,
        anchor,
    };
    Some((mark, next))
}

fn read_anchor(zone: &ByteReader, at: usize) -> Option<(MarkAnchor, usize)> {
    let zone_id = u16::try_from(zone.u32_at(at + 2)?).ok()?;
    match zone.u16_at(at)? {
        0 => Some((MarkAnchor::Unplaced, at + 8)),
        2 => {
            let (start, end) = (zone.u32_at(at + 6)?, zone.u32_at(at + 10)?);
            (start <= end).then_some((MarkAnchor::Text { zone_id, start, end }, at + 14))
        }
        3 => {
            let index = zone.u16_at(at + 6)?;
            Some((MarkAnchor::Object { zone_id, index }, at + 8))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::{read_list, ByteReader, MarkAnchor, LIST_HEADER, RECORD};

    /// A list of one mark named `name`, no kind data, anchor kind `anchor`.
    fn list(kind: [u8; 4], name: &[u8], anchor: u16) -> Vec<u8> {
        let mut out = b"MARK\0\x02\0\x01".to_vec();
        out.extend_from_slice(&kind);
        out.resize(LIST_HEADER, 0);
        let mut record = vec![0u8; RECORD];
        record[16] = 7;
        record[22] = u8::try_from(name.len()).unwrap();
        record[23..23 + name.len().min(31)].copy_from_slice(&name[..name.len().min(31)]);
        out.extend_from_slice(&record);
        out.extend_from_slice(&[0, 0, 0, 0]);
        out.extend_from_slice(&anchor.to_be_bytes());
        out.extend_from_slice(&[0; 6]);
        out
    }

    fn read(bytes: &[u8]) -> Option<Vec<MarkAnchor>> {
        let mut marks = Vec::new();
        read_list(&ByteReader::new(bytes), 0, 0, &mut marks)?;
        Some(marks.into_iter().map(|m| m.anchor).collect())
    }

    #[test]
    fn reads_an_unplaced_bookmark() {
        assert_eq!(
            read(&list(*b"Book", b"Intro", 0)),
            Some(vec![MarkAnchor::Unplaced])
        );
    }

    #[test]
    fn refuses_other_tags_kinds_long_names_and_anchor_kinds() {
        let mut bytes = list(*b"Book", b"Intro", 0);
        bytes[0] = b'W';
        assert_eq!(read(&bytes), None);
        assert_eq!(read(&list(*b"Note", b"Intro", 0)), None);
        assert_eq!(read(&list(*b"Book", &[b'n'; 32], 0)), None);
        assert_eq!(read(&list(*b"Book", b"Intro", 5)), None);
    }
}
