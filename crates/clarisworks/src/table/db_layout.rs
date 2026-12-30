//! Database layouts: the lists after a database's cell table that name each layout, its
//! graphics zone and its parts (header, body, summaries, footer), then the record list
//! that orders the records. Which layout is current sits in the database `DSET` zone.
//! Layout: `docs/format/database.md`.

use crate::byte_reader::ByteReader;
use crate::table::db_part::{LayoutPart, PartKind};
use crate::table::list_zone::parse_list_zone;
use serde::Serialize;

/// At most this many layouts are read (the corpus has up to 8).
const MAX_LAYOUTS: usize = 256;
/// Bytes of a layout zone's list header (count, a word, entry size, header size, a word).
const LIST_HEADER: usize = 12;
/// Room for the layout name (Pascal string) in the layout zone header.
const NAME_ROOM: usize = 32;
const NAME_AT: usize = 12;

/// One database layout.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DatabaseLayout {
    /// The layout's name (document encoding).
    pub name: Vec<u8>,
    /// The graphics zone holding the layout's objects (fields, labels, shapes).
    pub graphics_zone: u16,
    /// Records printed side by side (labels layouts: 2 or 3; otherwise 1).
    pub columns: u16,
    /// The parts in stored order (top to bottom).
    pub parts: Vec<LayoutPart>,
}

impl DatabaseLayout {
    /// The height of the parts of `kind` together.
    #[must_use]
    pub fn height_of(&self, kind: PartKind) -> f32 {
        self.parts
            .iter()
            .filter(|part| part.kind == kind)
            .map(|part| f32::from(part.height))
            .sum()
    }

    /// Where the part of `kind` starts, from the layout's top; `None` without one.
    #[must_use]
    pub fn top_of(&self, kind: PartKind) -> Option<f32> {
        let index = self.parts.iter().position(|part| part.kind == kind)?;
        Some(
            self.parts[..index]
                .iter()
                .map(|part| f32::from(part.height))
                .sum(),
        )
    }
}

/// The layout lists and the record list read after a database's cell table.
#[derive(Debug, Default)]
pub struct LayoutLists {
    pub layouts: Vec<DatabaseLayout>,
    /// Cell-table rows of the records in their shown order.
    pub record_rows: Vec<u32>,
}

/// Reads the layout id list at `at` (the end of the cell table), each layout's part zone
/// and field list, then the record list. Empty when the layout lists do not validate; the
/// record list is read only after valid layouts.
pub fn read_layouts(reader: &ByteReader, at: usize) -> LayoutLists {
    let Some(ids) = parse_list_zone(reader, at).filter(|z| z.entry_size == 4 && z.count <= MAX_LAYOUTS)
    else {
        return LayoutLists::default();
    };
    let mut pos = ids.end;
    let mut layouts = Vec::with_capacity(ids.count);
    for _ in 0..ids.count {
        let Some((layout, end)) = read_layout(reader, pos) else {
            return LayoutLists::default();
        };
        let Some(fields) = parse_list_zone(reader, end) else {
            return LayoutLists::default();
        };
        layouts.push(layout);
        pos = fields.end;
    }
    let record_rows = read_record_rows(reader, pos).unwrap_or_default();
    LayoutLists { layouts, record_rows }
}

/// One layout zone: a list zone whose header holds the graphics zone id (+2), the columns
/// (+4) and the name (+12); its 6- or 8-byte entries are the parts. Some files keep bytes
/// after the entries (public `Asset Management`), so the length may exceed them.
fn read_layout(reader: &ByteReader, at: usize) -> Option<(DatabaseLayout, usize)> {
    let len = reader.u32_at(at)? as usize;
    let body = at.checked_add(4)?;
    let end = body.checked_add(len)?;
    reader.slice(body, len)?;
    let count = usize::from(reader.u16_at(body)?);
    let entry_size = usize::from(reader.u16_at(body + 6)?);
    let header_size = usize::from(reader.u16_at(body + 8)?);
    let header = body + LIST_HEADER;
    let entries = header.checked_add(header_size)?;
    if !(6..=8).contains(&entry_size) || header_size < NAME_AT + NAME_ROOM {
        return None;
    }
    if entries.checked_add(count.checked_mul(entry_size)?)? > end {
        return None;
    }
    let name_len = usize::from(reader.u8_at(header + NAME_AT)?);
    if name_len >= NAME_ROOM {
        return None;
    }
    let name = reader.slice(header + NAME_AT + 1, name_len)?.to_vec();
    let graphics_zone = reader.u16_at(header + 2)?;
    let columns = reader.u16_at(header + 4)?;
    if graphics_zone == 0 || columns == 0 {
        return None;
    }
    let parts = (0..count)
        .map(|i| {
            let entry = entries + i * entry_size;
            Some(LayoutPart {
                kind: PartKind::from_byte(reader.u8_at(entry)?),
                key: reader.u8_at(entry + 1)?,
                height: reader.u16_at(entry + 4)?,
            })
        })
        .collect::<Option<Vec<_>>>()?;
    let layout = DatabaseLayout {
        name,
        graphics_zone,
        columns,
        parts,
    };
    Some((layout, end))
}

/// The record list after the layouts: 4-byte (generations 1–3) or 16-byte (4–5) entries
/// whose first word is the record's cell-table row, in the order the records are shown.
fn read_record_rows(reader: &ByteReader, at: usize) -> Option<Vec<u32>> {
    let list = parse_list_zone(reader, at)?;
    if list.entry_size < 2 {
        return None;
    }
    (0..list.count)
        .map(|i| reader.u16_at(list.entries + i * list.entry_size).map(u32::from))
        .collect()
}

/// The current layout: the first word of the database zone's window record, 72 bytes
/// after the `DSET` tag when the zone header is 88 bytes (generations 1–3), 96 when it is
/// 122 (generations 4–5). `None` for other header sizes.
pub fn read_current_layout(reader: &ByteReader, tag: usize) -> Option<u16> {
    let header_size = reader.u16_at(tag.checked_add(16)?)?;
    let at = match header_size {
        88 => 72,
        122 => 96,
        _ => return None,
    };
    reader.u16_at(tag + at)
}

#[cfg(test)]
#[path = "db_layout_test.rs"]
mod tests;
