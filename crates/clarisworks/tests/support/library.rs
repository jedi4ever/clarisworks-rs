//! Builds ClarisWorks 5 clip-art libraries (`CWLi`) for tests, mirroring
//! `docs/format/libraries.md`: the 358-byte library header, the style lists (`STYL` … `FNTM`)
//! with no `STYL` wrapper and no end table, the entry-name list (34-byte records: a 1, then
//! the name as a Pascal string), the zone-handle list, then zone 1 with one object per entry
//! and the zones the entries link.
#![allow(dead_code, clippy::cast_possible_truncation)]

use super::graphics::{graphics_zone, record, RecordSpec};
use super::layout::{text_zone, FRAME};
use super::styles::{font_name_record, record_list, tagged_list};

/// Where the style lists start: the header's length.
pub const HEADER_LEN: usize = 0x166;

/// One entry: its name, the zone-1 object and the zones that object links.
pub struct EntrySpec {
    pub name: Vec<u8>,
    pub object: RecordSpec,
    pub zones: Vec<Vec<u8>>,
}

impl EntrySpec {
    /// A shape entry (`type_id` 3 rectangle, 5 oval) with `bounds` (top, left, bottom, right).
    pub fn shape(name: &[u8], type_id: u8, bounds: [f32; 4]) -> Self {
        EntrySpec {
            name: name.to_vec(),
            object: RecordSpec::new(type_id, bounds),
            zones: vec![],
        }
    }

    /// A text entry: a text box showing zone `zone_id`, which holds `text`.
    pub fn text(name: &[u8], zone_id: u16, bounds: [f32; 4], text: &[u8]) -> Self {
        EntrySpec {
            name: name.to_vec(),
            object: RecordSpec::zone_link(bounds, zone_id, 0),
            zones: vec![text_zone(5, zone_id, FRAME, text)],
        }
    }

    /// A group entry: group zone `zone_id` holding `records` (stored relative to the group).
    pub fn group(name: &[u8], zone_id: u16, bounds: [f32; 4], records: &[Vec<u8>]) -> Self {
        EntrySpec {
            name: name.to_vec(),
            object: RecordSpec::zone_link(bounds, zone_id, 0),
            zones: vec![graphics_zone(5, zone_id, records)],
        }
    }
}

/// The library header: generation 5, `CWLi`, creator `BOBO`, the creating version and the
/// name of the entry the palette showed last.
pub fn library_header(shown: &[u8]) -> Vec<u8> {
    let mut out = vec![0u8; HEADER_LEN];
    out[..4].copy_from_slice(&[5, 0x07, 0x75, 0]);
    out[4..8].copy_from_slice(b"CWLi");
    out[8..12].copy_from_slice(b"BOBO");
    out[12..16].copy_from_slice(&[5, 0x07, 0x75, 0]);
    out[0x50] = shown.len() as u8;
    out[0x51..0x51 + shown.len()].copy_from_slice(shown);
    out
}

/// One 34-byte entry-name record.
pub fn name_record(name: &[u8]) -> Vec<u8> {
    let mut out = vec![1, name.len() as u8];
    out.extend_from_slice(name);
    out.resize(34, 0);
    out
}

/// The style lists of a library: style definitions, a ruler-free set and the font table.
pub fn style_lists() -> Vec<u8> {
    let font = font_name_record(0, 0, b"Helvetica");
    let mut out = tagged_list(*b"STYL", 28, &[]);
    out.extend(tagged_list(*b"CHAR", 20, &[]));
    out.extend(0u32.to_be_bytes()); // an empty list, as between NAME and FNTM
    out.extend(tagged_list(*b"FNTM", 68, &[&font]));
    out
}

/// A library holding `entries` in palette order, with `names` as its name list (normally
/// the entries' own names).
pub fn library_with_names(entries: &[EntrySpec], names: &[&[u8]]) -> Vec<u8> {
    let mut out = library_header(names.first().copied().unwrap_or_default());
    out.extend(style_lists());
    let records: Vec<Vec<u8>> = names.iter().map(|n| name_record(n)).collect();
    let refs: Vec<&[u8]> = records.iter().map(Vec::as_slice).collect();
    out.extend(record_list(34, 0, &[], &refs));
    out.extend(record_list(4, 0, &[], &[]));
    let objects: Vec<Vec<u8>> = entries.iter().map(|e| record(5, &e.object)).collect();
    out.extend(graphics_zone(5, 1, &objects));
    for entry in entries {
        for zone in &entry.zones {
            out.extend_from_slice(zone);
        }
    }
    out.extend_from_slice(b"MRKS\0\x03\0\0\0\0\0\0");
    out
}

/// A library holding `entries`, named after them.
pub fn library(entries: &[EntrySpec]) -> Vec<u8> {
    let names: Vec<&[u8]> = entries.iter().map(|e| e.name.as_slice()).collect();
    library_with_names(entries, &names)
}

/// Three entries: a rectangle, an oval and a text box.
pub fn three_entries() -> Vec<EntrySpec> {
    vec![
        EntrySpec::shape(b"Box", 3, [10.0, 20.0, 60.0, 120.0]),
        EntrySpec::shape(b"Ball", 5, [200.0, 0.0, 240.0, 40.0]),
        EntrySpec::text(b"Caption", 2, [300.0, 10.0, 330.0, 210.0], b"Hello library"),
    ]
}
