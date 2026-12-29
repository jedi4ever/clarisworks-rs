//! The end table (`ETBL`) of v2–6 files: a directory of the zones stored
//! after the document's main zones (`STYL`, `DSUM`, `SNAP`, …).
//!
//! The last 20 bytes of the file start with the offset of the `ETBL` tag;
//! the table is the tag, a size, then (size − 16) / 8 entries of a tag and
//! an offset, the last entry being the table itself. Source: libmwaw
//! `ClarisWksDocument::readEndTable`; corpus: holds for all 332 v4–6 files.

use crate::byte_reader::ByteReader;

/// Byte range of the zone the end table lists under `tag`: from its offset
/// to the next entry's offset (or the end of the file).
pub fn find_zone(reader: &ByteReader, file_len: usize, tag: [u8; 4]) -> Option<(usize, usize)> {
    let entries = read_entries(reader, file_len)?;
    let index = entries.iter().position(|(name, _)| *name == tag)?;
    let start = entries[index].1;
    let end = entries.get(index + 1).map_or(file_len, |next| next.1);
    Some((start, end))
}

const TRAILER: usize = 20;

fn read_entries(reader: &ByteReader, file_len: usize) -> Option<Vec<([u8; 4], usize)>> {
    let table = reader.u32_at(file_len.checked_sub(TRAILER)?)? as usize;
    if table >= file_len - TRAILER || reader.slice(table, 4)? != b"ETBL" {
        return None;
    }
    let size = reader.u32_at(table + 4)? as usize;
    if size <= 16 || size % 8 != 0 || table.checked_add(8)?.checked_add(size)? != file_len {
        return None;
    }
    let count = (size - 16) / 8;
    let mut entries: Vec<([u8; 4], usize)> = Vec::with_capacity(count);
    for i in 0..count {
        let at = table + 8 + i * 8;
        let name: [u8; 4] = reader.slice(at, 4)?.try_into().ok()?;
        let offset = reader.u32_at(at + 4)? as usize;
        let after_previous = entries.last().map_or(4, |prev| prev.1 + 4);
        if offset < after_previous || (i + 1 != count && offset + 4 > table) {
            return None;
        }
        entries.push((name, offset));
    }
    Some(entries)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file_with_table(entries: &[(&[u8; 4], u32)], table_at: usize) -> Vec<u8> {
        let mut out = vec![0u8; table_at];
        out.extend_from_slice(b"ETBL");
        let size = u32::try_from(entries.len() * 8 + 16).unwrap();
        out.extend_from_slice(&size.to_be_bytes());
        for (name, offset) in entries {
            out.extend_from_slice(*name);
            out.extend_from_slice(&offset.to_be_bytes());
        }
        out.extend_from_slice(&[0xf0; 16]);
        out
    }

    #[test]
    fn finds_a_zone_and_its_end() {
        let bytes = file_with_table(&[(b"DSUM", 10), (b"STYL", 30), (b"ETBL", 60)], 60);
        let reader = ByteReader::new(&bytes);
        assert_eq!(find_zone(&reader, bytes.len(), *b"STYL"), Some((30, 60)));
        assert_eq!(find_zone(&reader, bytes.len(), *b"FNTM"), None);
    }

    #[test]
    fn rejects_offsets_out_of_order_and_truncated_files() {
        let bytes = file_with_table(&[(b"STYL", 30), (b"DSUM", 10), (b"ETBL", 60)], 60);
        assert_eq!(find_zone(&ByteReader::new(&bytes), bytes.len(), *b"STYL"), None);
        let good = file_with_table(&[(b"STYL", 30), (b"ETBL", 60)], 60);
        for len in 0..good.len() {
            assert_eq!(find_zone(&ByteReader::new(&good[..len]), len, *b"STYL"), None);
        }
    }
}
