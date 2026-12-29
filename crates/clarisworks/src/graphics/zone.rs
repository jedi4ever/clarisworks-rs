//! A graphics zone (`DSET` kind 0, libmwaw "GroupDef"): the drawing layer
//! of a document, a master page, or a group of objects.

use crate::byte_reader::ByteReader;
use crate::graphics::group_data::read_group_data;
use crate::graphics::object::{GraphicObject, ObjectKind, ZoneKind};
use crate::graphics::record::{parse_record, Record};
use crate::graphics::zone_header::{parse_zone_header, ZoneHeader};
use crate::Generation;
use serde::Serialize;
use std::collections::HashMap;

/// One graphics zone and its objects in drawing order.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct GraphicsZone {
    /// File offset of the `DSET` tag.
    pub offset: usize,
    /// The zone's id.
    pub zone_id: u16,
    /// The objects, in drawing order.
    pub objects: Vec<GraphicObject>,
    /// Width and height from the page record before the objects, when set.
    pub page_size: Option<(f32, f32)>,
}

/// The page record sits just before the object records.
const PAGE_RECORD_SIZE: usize = 42;
const KIND_GRAPHICS: u8 = 0;

/// Reads the graphics zone at `offset`; `None` unless every record fits.
pub fn parse_graphics_zone(
    reader: &ByteReader,
    offset: usize,
    generation: Generation,
) -> Option<GraphicsZone> {
    let header = parse_zone_header(reader, offset)?;
    if header.kind != KIND_GRAPHICS || header.record_size == 0 && header.record_count > 0 {
        return None;
    }
    let mut records: Vec<Record> = (0..header.record_count)
        .map(|i| {
            let at = header.records_start + i * header.record_size;
            parse_record(reader, at, header.record_size, generation)
        })
        .collect::<Option<_>>()?;
    read_group_data(reader, header.end, &mut records, generation);
    let objects = records
        .into_iter()
        .zip(0u32..)
        .map(|(record, z_order)| GraphicObject {
            z_order,
            ..record.object
        })
        .collect();
    Some(GraphicsZone {
        offset,
        zone_id: header.zone_id,
        objects,
        page_size: page_size(reader, &header),
    })
}

// Page sizes are a few thousand points; f32 holds them exactly.
#[allow(clippy::cast_precision_loss)]
fn page_size(reader: &ByteReader, header: &ZoneHeader) -> Option<(f32, f32)> {
    let at = header.records_start.checked_sub(PAGE_RECORD_SIZE)?;
    if at < header.offset + 24 {
        return None;
    }
    let width = reader.i32_at(at + 8)?;
    let height = reader.i32_at(at + 12)?;
    (width > 0 && height > 0).then_some((width as f32, height as f32))
}

/// Turns zone links into text frames, groups or typed zone frames, using
/// the kind byte of every zone in the file (`kinds`: zone id → kind byte).
pub fn resolve_links(zones: &mut [GraphicsZone], kinds: &HashMap<u16, u8>) {
    for object in zones.iter_mut().flat_map(|zone| zone.objects.iter_mut()) {
        let ObjectKind::Zone {
            zone_id, link_index, ..
        } = object.kind
        else {
            continue;
        };
        object.kind = match kinds.get(&zone_id).map(|&byte| ZoneKind::from_byte(byte)) {
            Some(ZoneKind::Text) => ObjectKind::TextFrame { zone_id, link_index },
            Some(ZoneKind::Graphics) => ObjectKind::Group { zone_id },
            Some(kind) => ObjectKind::Zone {
                zone_id,
                link_index,
                kind,
            },
            None => ObjectKind::Zone {
                zone_id,
                link_index,
                kind: ZoneKind::Missing,
            },
        };
    }
}
