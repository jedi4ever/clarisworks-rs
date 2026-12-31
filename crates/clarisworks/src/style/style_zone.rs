//! The v4–6 `STYL` zone: a sequence of record lists, each tagged in its
//! header (`STYL` style definitions, `CHAR`, `CELL`, `GRPH`, `RULR`
//! rulers, `LKUP` lookup, `NAME` style names, `FNTM` font names, `HASH`…).
//!
//! The zone is found through the end table. It starts with the `STYL` tag,
//! then (v5–6 only) a 32-bit length, then the lists up to the next end-table
//! entry. Lists shorter than 16 bytes carry no tag and are skipped. Source:
//! libmwaw `ClarisWksStyleManager::readStyles`, `readGenStyle`; corpus: the
//! walk ends exactly at the zone end in all 332 v4–6 files.

use super::end_table::find_zone;
use super::record_list::{read_record_list, RecordList};
use crate::byte_reader::ByteReader;
use crate::Generation;

/// The tagged lists of the style zone, in file order.
#[derive(Debug, Default)]
pub struct StyleZone<'a> {
    lists: Vec<RecordList<'a>>,
}

impl<'a> StyleZone<'a> {
    /// The first list with this tag.
    pub fn list(&self, tag: [u8; 4]) -> Option<&RecordList<'a>> {
        self.lists.iter().find(|list| list.tag() == Some(tag))
    }

    /// The first list of a given shape (lists without a tag, like gradients).
    pub fn find(&self, shape: impl Fn(&RecordList<'a>) -> bool) -> Option<&RecordList<'a>> {
        self.lists.iter().find(|list| shape(list))
    }
}

/// Lists this short (size word included) have no room for a tag.
const MIN_TAGGED_LIST: usize = 4 + 16;

/// Reads the style zone; empty when the generation has none (v1–3) or the
/// end table does not point to a valid one. The walk follows the size
/// words and stops at the first one that runs past the zone; a list whose
/// fields do not validate is skipped (its size word still chains).
pub fn read_style_zone<'a>(
    reader: &ByteReader<'a>,
    file_len: usize,
    generation: Generation,
) -> StyleZone<'a> {
    let zone = StyleZone::default();
    let first_list = match generation {
        Generation::ClarisWorks1 | Generation::ClarisWorks2To3 => return zone,
        Generation::ClarisWorks4 => 4,
        Generation::ClarisWorks5 | Generation::AppleWorks6 => 8,
    };
    let Some((start, end)) = find_zone(reader, file_len, *b"STYL") else {
        return zone;
    };
    if reader.slice(start, 4) != Some(b"STYL") {
        return zone;
    }
    read_lists(reader, start + first_list, end)
}

/// The style lists of a clip-art library: from the end of its header to the end of its
/// `FNTM` list (no `STYL` wrapper, no end table); empty when the chain does not validate.
pub fn read_library_style_zone<'a>(reader: &ByteReader<'a>) -> StyleZone<'a> {
    match crate::library::library_lists(reader) {
        Some(lists) => read_lists(reader, crate::library::HEADER_LEN, lists.style_end),
        None => StyleZone::default(),
    }
}

/// The lists chained from `offset` up to `end`.
fn read_lists<'a>(reader: &ByteReader<'a>, mut offset: usize, end: usize) -> StyleZone<'a> {
    let mut zone = StyleZone::default();
    while offset < end {
        let Some(size) = reader.u32_at(offset).map(|s| s as usize) else {
            break;
        };
        let next = offset + 4 + size;
        if next > end {
            break;
        }
        if 4 + size >= MIN_TAGGED_LIST {
            if let Some(list) = read_record_list(reader, offset, false) {
                zone.lists.push(list);
            }
        }
        offset = next;
    }
    zone
}
