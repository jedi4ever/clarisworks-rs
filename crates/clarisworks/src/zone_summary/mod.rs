//! A summary of every non-text `DSET` zone: its id, its kind and, for
//! graphics groups, the objects it holds. Enough to resolve inline-graphic
//! tokens; the full graphics layer is separate work (roadmap 0.4).
//! Layout: `docs/format/text-tokens.md`.

mod group_objects;

pub use group_objects::GroupObject;

use crate::byte_reader::ByteReader;
use crate::Generation;
use serde::Serialize;

/// The zone-kind byte of a `DSET` zone (offset 20).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum ZoneKind {
    /// 0: a graphics group (drawing objects, text boxes, pictures).
    Graphics,
    /// 1: text (parsed as a `TextFrame`).
    Text,
    Spreadsheet,
    Database,
    Bitmap,
    Presentation,
    Table,
}

impl ZoneKind {
    fn from_byte(byte: u8) -> Option<ZoneKind> {
        Some(match byte {
            0 => ZoneKind::Graphics,
            1 => ZoneKind::Text,
            2 => ZoneKind::Spreadsheet,
            3 => ZoneKind::Database,
            4 => ZoneKind::Bitmap,
            5 => ZoneKind::Presentation,
            6 => ZoneKind::Table,
            _ => return None,
        })
    }
}

/// One non-text zone.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ZoneSummary {
    /// File offset of the `DSET` tag.
    pub offset: usize,
    pub zone_id: u16,
    pub kind: ZoneKind,
    /// Objects of a graphics group, in record order; empty for other kinds
    /// and for groups whose sizes do not add up.
    pub objects: Vec<GroupObject>,
}

/// Offsets inside a `DSET` zone, from its tag.
mod field {
    pub const SIZE: usize = 4;
    pub const ZONE_KIND: usize = 20;
    pub const ZONE_ID: usize = 22;
    /// The smallest zone that holds the fields above.
    pub const MIN_SIZE: usize = 16;
}

/// Summarises the zone at `offset` unless it is a text zone, does not fit
/// in the file or has an unknown kind byte.
pub fn summarise_zone(reader: &ByteReader, offset: usize, generation: Generation) -> Option<ZoneSummary> {
    let at = |field: usize| offset.checked_add(field);
    let size = reader.u32_at(at(field::SIZE)?)? as usize;
    if size < field::MIN_SIZE {
        return None;
    }
    reader.slice(offset, size.checked_add(8)?)?;
    let kind = ZoneKind::from_byte(reader.u8_at(at(field::ZONE_KIND)?)?)?;
    if kind == ZoneKind::Text {
        return None;
    }
    let objects = if kind == ZoneKind::Graphics {
        group_objects::read(reader, offset, size, generation).unwrap_or_default()
    } else {
        Vec::new()
    };
    Some(ZoneSummary {
        offset,
        zone_id: reader.u16_at(at(field::ZONE_ID)?)?,
        kind,
        objects,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn zone(kind: u8, size: u32) -> Vec<u8> {
        let mut out = vec![0u8; 8 + size as usize];
        out[..4].copy_from_slice(b"DSET");
        out[4..8].copy_from_slice(&size.to_be_bytes());
        out[20] = kind;
        out[22..24].copy_from_slice(&7u16.to_be_bytes());
        out
    }

    #[test]
    fn summarises_non_text_zones_only() {
        let bytes = zone(2, 40);
        let summary = summarise_zone(&ByteReader::new(&bytes), 0, Generation::ClarisWorks5).unwrap();
        assert_eq!((summary.zone_id, summary.kind), (7, ZoneKind::Spreadsheet));
        let text = zone(1, 40);
        assert!(summarise_zone(&ByteReader::new(&text), 0, Generation::ClarisWorks5).is_none());
    }

    #[test]
    fn rejects_zones_past_the_end_or_of_unknown_kind() {
        let bytes = zone(2, 40);
        assert!(summarise_zone(&ByteReader::new(&bytes[..30]), 0, Generation::ClarisWorks5).is_none());
        let odd = zone(9, 40);
        assert!(summarise_zone(&ByteReader::new(&odd), 0, Generation::ClarisWorks5).is_none());
    }
}
