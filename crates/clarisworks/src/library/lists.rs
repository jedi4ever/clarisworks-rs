//! The list chain after a library's header: the style lists (`STYL`, `CHAR`, `CELL`,
//! `GRPH`, `RULR`, `LKUP`, `NAME`, untagged and empty lists, `FNTM`), then the entry-name
//! list, then a list of zone handles, then the first `DSET`. Every list is a record list
//! (`style::read_record_list`) chained by its size word. Corpus: the same chain in all 54
//! public libraries, the name list always right after `FNTM` (34-byte records, no header).

use crate::byte_reader::ByteReader;
use crate::style::read_record_list;

/// The library header's length: the style lists start here.
pub const HEADER_LEN: usize = 0x166;
/// One entry-name record: a byte (1 in all 1,173 public entries), then a Pascal string.
const NAME_RECORD: usize = 34;
/// Longest name a record holds (length byte plus 32 bytes after the leading byte).
const MAX_NAME: usize = NAME_RECORD - 2;

/// Where the style lists end and what the name list says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LibraryLists {
    /// File offset just past the `FNTM` list: the style lists are `HEADER_LEN..style_end`.
    pub style_end: usize,
    /// The entry names in palette order, raw bytes.
    pub names: Vec<Vec<u8>>,
}

/// Walks the chain from the header; `None` when a size word runs past the file, the chain
/// reaches a `DSET` before a name list, or the list after `FNTM` is not a name list.
pub fn library_lists(reader: &ByteReader) -> Option<LibraryLists> {
    let mut offset = HEADER_LEN;
    let mut after_fonts = false;
    while reader.slice(offset, 4)? != b"DSET" {
        let size = usize::try_from(reader.u32_at(offset)?).ok()?;
        let next = offset.checked_add(4)?.checked_add(size)?;
        reader.slice(offset, next - offset)?;
        if size > 0 {
            let list = read_record_list(reader, offset, false);
            if after_fonts {
                let list =
                    list.filter(|l| l.header.is_empty() && l.records.iter().all(|r| r.len() == NAME_RECORD))?;
                let names = list
                    .records
                    .iter()
                    .map(|r| name_of(r))
                    .collect::<Option<Vec<_>>>()?;
                return Some(LibraryLists {
                    style_end: offset,
                    names,
                });
            }
            after_fonts = list.and_then(|l| l.tag()) == Some(*b"FNTM");
        }
        offset = next;
    }
    None
}

fn name_of(record: &[u8]) -> Option<Vec<u8>> {
    let len = usize::from(*record.get(1)?);
    (len <= MAX_NAME).then(|| record.get(2..2 + len).map(<[u8]>::to_vec))?
}

/// The Pascal string at `at` (length byte, then the bytes), at most `max` long.
pub fn pascal_string(reader: &ByteReader, at: usize, max: usize) -> Option<Vec<u8>> {
    let len = usize::from(reader.u8_at(at)?);
    (len <= max).then(|| reader.slice(at + 1, len).map(<[u8]>::to_vec))?
}
