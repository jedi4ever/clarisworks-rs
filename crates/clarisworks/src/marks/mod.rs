//! Bookmarks, URL links and document links: the `MARK` zone the end table lists
//! (layout and sources: `docs/format/marks.md`).
//!
//! The zone is a `MARK` tag, its size, an `MRKS` header with the number of lists, then one
//! list per kind (`Book`, `LURL`, `LDOC`), each a header and its marks. Only ClarisWorks 5
//! lists are read: AppleWorks 6 stores them differently (libmwaw
//! `ClarisWksDocument::readMARKList`) and no sample has one to check against.

mod list;

use crate::byte_reader::ByteReader;
use crate::style::find_zone;
use crate::Generation;
use serde::Serialize;

/// One mark: a named bookmark, a link to a URL or a link to a bookmark or document.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Mark {
    /// File offset of the mark's record.
    pub offset: usize,
    /// The mark's id; a document link names its bookmark by this id.
    pub id: u16,
    /// The name shown in the Bookmarks / Links palette (document encoding, ≤ 31 bytes).
    pub name: Vec<u8>,
    /// Bookmark, URL link or document link.
    pub kind: MarkKind,
    /// Where it sits.
    pub anchor: MarkAnchor,
}

/// What a mark is.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum MarkKind {
    /// A bookmark (`Book`): a place links can go to.
    Bookmark,
    /// A URL link (`LURL`); `target` is the URL as stored (document encoding).
    Url {
        /// The URL as stored (document encoding).
        target: Vec<u8>,
    },
    /// A document link (`LDOC`): to the bookmark with this id in the same document, or
    /// (`None`) to another file, which the link stores as a Mac alias.
    DocumentLink {
        /// The id of the bookmark linked to; `None` for a link to another file.
        bookmark: Option<u16>,
    },
}

/// Where a mark sits.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum MarkAnchor {
    /// Not tied to any text or object.
    Unplaced,
    /// Characters `start..end` (byte positions) of the text frame with this zone id.
    Text {
        /// The text frame's zone id.
        zone_id: u16,
        /// First byte position.
        start: u32,
        /// Byte position after the last character.
        end: u32,
    },
    /// Object `index` of the graphics zone `zone_id` (a picture or button).
    Object {
        /// The graphics zone.
        zone_id: u16,
        /// The object's index in the zone.
        index: u16,
    },
}

impl Mark {
    /// The text range `(zone_id, start, end)` of a text-anchored mark.
    #[must_use]
    pub fn text_range(&self) -> Option<(u16, usize, usize)> {
        match self.anchor {
            MarkAnchor::Text { zone_id, start, end } => Some((zone_id, start as usize, end as usize)),
            _ => None,
        }
    }
}

/// Size of the zone header: `MARK`, size, then the 30-byte `MRKS` header.
const HEADER: usize = 8 + 30;
/// Where the `MRKS` header keeps the number of lists.
const LIST_COUNT: usize = 14;

/// Reads the marks of the file; none when the zone is missing or does not validate.
pub fn parse_marks(reader: &ByteReader, file_len: usize, generation: Generation) -> Vec<Mark> {
    if generation != Generation::ClarisWorks5 {
        return Vec::new();
    }
    let Some((start, end)) = find_zone(reader, file_len, *b"MARK") else {
        return Vec::new();
    };
    let Some(zone) = reader.slice(start, end - start) else {
        return Vec::new();
    };
    let zone_reader = ByteReader::new(zone);
    let valid = zone.starts_with(b"MARK")
        && zone_reader.u32_at(4).map(|size| size as usize) == Some(zone.len().wrapping_sub(8))
        && zone.get(8..12) == Some(b"MRKS".as_slice());
    let Some(lists) = zone_reader.u16_at(LIST_COUNT).filter(|_| valid) else {
        return Vec::new();
    };
    let mut marks = Vec::new();
    let mut at = HEADER;
    for _ in 0..lists {
        match list::read_list(&zone_reader, at, start, &mut marks) {
            Some(next) => at = next,
            None => break,
        }
    }
    marks
}
