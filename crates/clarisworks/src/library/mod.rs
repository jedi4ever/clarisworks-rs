//! ClarisWorks 5 clip-art libraries (File > Library; signature `CWLi`, `docs/format/libraries.md`).
//!
//! A library is laid out like a drawing without its document header: a 358-byte library
//! header, the style lists a document keeps in its `STYL` zone (no wrapper, no end table),
//! a list naming the entries, a list of zone handles, then the zones. Zone 1 holds one
//! object per entry (usually a group) in palette order; the n-th name belongs to the n-th
//! object. Evidence: the 54 public libraries of ClarisWorks 5.0 (1,173 entries, names and
//! objects pair up in all of them; text entries show their own name's words).

mod document_api;
mod lists;

pub(crate) use document_api::library_text;
pub(crate) use lists::{library_lists, HEADER_LEN};

use crate::byte_reader::ByteReader;
use crate::graphics::GraphicsZone;
use crate::limits::{LimitExceeded, LimitKind, Limits};
use crate::{Encoding, GraphicObject, ObjectKind, Rect, ZoneKind};
use serde::Serialize;

/// Zone 1: the library's entry objects.
const ENTRY_ZONE: u16 = 1;
/// Where the header keeps the name of the entry the palette showed last (a Pascal string).
const SHOWN_NAME_AT: usize = 0x50;

/// What an entry is made of, from its zone-1 object.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[non_exhaustive]
pub enum LibraryEntryKind {
    /// A group of drawing objects (most clip art).
    Drawing,
    /// One shape: rectangle, oval, line, arc, polygon …
    Shape,
    /// One picture (PICT).
    Picture,
    /// A painting frame (a bitmap zone).
    Painting,
    /// A text box.
    Text,
    /// Another kind of frame (spreadsheet, table …).
    Other,
}

impl LibraryEntryKind {
    /// A lower-case word for the kind (`drawing`, `shape`, `picture`, `painting`, `text`, `other`).
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            LibraryEntryKind::Drawing => "drawing",
            LibraryEntryKind::Shape => "shape",
            LibraryEntryKind::Picture => "picture",
            LibraryEntryKind::Painting => "painting",
            LibraryEntryKind::Text => "text",
            LibraryEntryKind::Other => "other",
        }
    }
}

/// One entry of a library, in palette order.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct LibraryEntry {
    /// The entry's name, raw bytes in the document encoding (empty when the name list did
    /// not pair up with the entries).
    pub name: Vec<u8>,
    /// What the entry is made of.
    pub kind: LibraryEntryKind,
    /// The entry's bounds as stored (its position in the library's canvas carries no meaning).
    pub bounds: Rect,
    /// The zone-1 object; a group's objects are in its zone ([`crate::Document::library_entry_objects`]).
    pub object: GraphicObject,
}

impl LibraryEntry {
    /// The name decoded with `encoding`.
    #[must_use]
    pub fn name_text(&self, encoding: Encoding) -> String {
        encoding.decode(&self.name)
    }
}

/// A clip-art library's header facts and entries.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Library {
    /// The creator code at bytes 8–11 (`BOBO`, or `Bobo` in 14 of the 54 public libraries).
    pub creator: [u8; 4],
    /// Bytes 12–15: the version that created the library (`04000000` or `05 07 xx 00`).
    pub created_by: [u8; 4],
    /// The name of the entry the palette showed when the library was saved (raw bytes).
    pub shown: Vec<u8>,
    /// The entries in palette order.
    pub entries: Vec<LibraryEntry>,
}

/// Reads the library of a file with the `CWLi` signature: its zone-1 objects, paired with
/// the name list. `Ok(None)` when zone 1 is missing.
///
/// # Errors
///
/// [`LimitExceeded`] when zone 1 holds more objects than [`Limits::max_library_entries`].
pub fn parse_library(
    reader: &ByteReader,
    graphics: &[GraphicsZone],
    limits: &Limits,
) -> Result<Option<Library>, LimitExceeded> {
    let Some(zone) = graphics.iter().find(|z| z.zone_id == ENTRY_ZONE) else {
        return Ok(None);
    };
    limits.check(LimitKind::LibraryEntries, zone.objects.len())?;
    let names = library_lists(reader)
        .map(|lists| lists.names)
        .filter(|names| names.len() == zone.objects.len())
        .unwrap_or_else(|| vec![Vec::new(); zone.objects.len()]);
    let entries = zone
        .objects
        .iter()
        .zip(names)
        .map(|(object, name)| LibraryEntry {
            name,
            kind: entry_kind(object),
            bounds: object.bounds,
            object: object.clone(),
        })
        .collect();
    let field = |at: usize| -> [u8; 4] {
        reader
            .slice(at, 4)
            .and_then(|s| s.try_into().ok())
            .unwrap_or_default()
    };
    Ok(Some(Library {
        creator: field(8),
        created_by: field(12),
        shown: lists::pascal_string(reader, SHOWN_NAME_AT, 255).unwrap_or_default(),
        entries,
    }))
}

fn entry_kind(object: &GraphicObject) -> LibraryEntryKind {
    match object.kind {
        ObjectKind::Group { .. }
        | ObjectKind::Zone {
            kind: ZoneKind::Graphics,
            ..
        } => LibraryEntryKind::Drawing,
        ObjectKind::Picture { .. } => LibraryEntryKind::Picture,
        ObjectKind::TextFrame { .. } => LibraryEntryKind::Text,
        ObjectKind::Zone {
            kind: ZoneKind::Painting,
            ..
        } => LibraryEntryKind::Painting,
        ObjectKind::Zone { .. } => LibraryEntryKind::Other,
        _ => LibraryEntryKind::Shape,
    }
}
