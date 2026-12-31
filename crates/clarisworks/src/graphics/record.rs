//! One object record (libmwaw `GroupDef` entry): type, style, bounds,
//! ordering, then type-specific bytes. Layout: `docs/format/graphics.md`.

use crate::byte_reader::ByteReader;
use crate::graphics::geometry::{read_point, Point, Rect};
use crate::graphics::object::{GraphicObject, ObjectKind, ZoneKind};
use crate::graphics::style::{GraphicStyle, StyleBytes};
use crate::Generation;

/// Object types as stored; generation 1 numbers them differently.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecordType {
    Zone,
    OldTextBox,
    Line,
    Rectangle,
    RoundRect,
    Oval,
    Arc,
    Polygon,
    Picture,
    Chart,
    DatabaseField,
    Movie,
    QuickTime,
    Unknown(u8),
}

impl RecordType {
    fn from_byte(byte: u8, generation: Generation) -> RecordType {
        use RecordType::{
            Arc, Chart, DatabaseField, Line, Movie, OldTextBox, Oval, Picture, Polygon, QuickTime, Rectangle,
            RoundRect, Unknown, Zone,
        };
        if generation == Generation::ClarisWorks1 {
            return match byte {
                1 => Zone,
                4 => Line,
                5 => Rectangle,
                6 => RoundRect,
                7 => Oval,
                8 => Arc,
                9 => Polygon,
                11 => Picture,
                12 => Chart,
                13 => DatabaseField,
                other => Unknown(other),
            };
        }
        match byte {
            1 => Zone,
            2 => Line,
            3 => Rectangle,
            4 => RoundRect,
            5 => Oval,
            6 => Arc,
            7 => Polygon,
            8 => Picture,
            9 => Chart,
            10 => DatabaseField,
            11 => OldTextBox,
            14 => Movie,
            18 => QuickTime,
            other => Unknown(other),
        }
    }
}

/// A decoded record plus what the data blocks after the zone must supply.
pub struct Record {
    pub object: GraphicObject,
    pub record_type: RecordType,
}

/// Decodes the record at `offset` (`size` bytes, already inside the file).
pub fn parse_record(
    reader: &ByteReader,
    offset: usize,
    size: usize,
    generation: Generation,
) -> Option<Record> {
    let old = generation == Generation::ClarisWorks1;
    let min_size = if old { 30 } else { 32 };
    if size < min_size {
        return None;
    }
    let rec = ByteReader::new(reader.slice(offset, size)?);
    let record_type = RecordType::from_byte(rec.u8_at(0)?, generation);
    let zone_type = rec.u8_at(2)?;
    let (line_pattern, fill_pattern, ordering, tail) = if old { (24, 25, 26, 28) } else { (25, 27, 28, 30) };
    let raw = StyleBytes {
        flags: rec.u8_at(1)?,
        zone_type,
        line_width: rec.i16_at(20)?,
        line_color: rec.u8_at(22)?,
        fill_color: rec.u8_at(23)?,
        line_pattern: rec.u8_at(line_pattern)?,
        fill_pattern: rec.u8_at(fill_pattern)?,
    };
    let corner = read_point(&rec, 4)?;
    let far_corner = read_point(&rec, 12)?;
    let bounds = Rect::from_corners(corner, far_corner);
    let kind = decode_kind(&rec, record_type, tail, [corner, far_corner], zone_type)?;
    let object = GraphicObject {
        offset,
        bounds,
        kind,
        z_order: 0,
        page: None,
        style: GraphicStyle {
            wrap_gutter: wrap_gutter(&rec, generation),
            ..GraphicStyle::from_bytes(&raw, generation)
        },
        rotation: rotation(&rec, size, generation, record_type).unwrap_or(0),
        zone_type,
        ordering: rec.i16_at(ordering)?,
    };
    Some(Record { object, record_type })
}

/// The wrap gutter byte of a ClarisWorks 5 or AppleWorks 6 record (`docs/format/graphics.md`).
fn wrap_gutter(rec: &ByteReader, generation: Generation) -> Option<u8> {
    matches!(generation, Generation::ClarisWorks5 | Generation::AppleWorks6)
        .then(|| rec.u8_at(39))
        .flatten()
}

fn decode_kind(
    rec: &ByteReader,
    record_type: RecordType,
    tail: usize,
    corners: [Point; 2],
    zone_type: u8,
) -> Option<ObjectKind> {
    let bounds = Rect::from_corners(corners[0], corners[1]);
    Some(match record_type {
        RecordType::Zone => ObjectKind::Zone {
            zone_id: rec.u16_at(tail + 2)?,
            link_index: rec.u16_at(tail + 6).unwrap_or(0),
            kind: ZoneKind::Missing,
        },
        RecordType::OldTextBox => ObjectKind::Zone {
            zone_id: 0,
            link_index: 0,
            kind: ZoneKind::Missing,
        },
        RecordType::Line => crate::graphics::shape::line(corners, zone_type & 1 != 0),
        RecordType::Rectangle => ObjectKind::Rectangle,
        RecordType::RoundRect => crate::graphics::shape::round_rect(rec, tail, bounds)?,
        RecordType::Oval => ObjectKind::Oval,
        RecordType::Arc => ObjectKind::Arc {
            start_angle: rec.i16_at(tail)?,
            sweep_angle: rec.i16_at(tail + 2)?,
        },
        RecordType::Polygon => ObjectKind::Polygon {
            points: vec![],
            closed: zone_type & 1 != 0,
            smooth: false,
        },
        RecordType::Picture => ObjectKind::Picture { data_offset: None },
        RecordType::Chart => ObjectKind::Chart(None),
        RecordType::DatabaseField => ObjectKind::DatabaseField,
        RecordType::Movie => ObjectKind::Movie,
        RecordType::QuickTime => ObjectKind::QuickTime { data_offset: None },
        RecordType::Unknown(byte) => ObjectKind::Unknown(byte),
    })
}

/// Shapes, frames and pictures of generations 4–6 end with a rotation word (v6: six bytes
/// before the end; frames: public `For Your Information`, `Newsletter 1`).
fn rotation(rec: &ByteReader, size: usize, generation: Generation, record_type: RecordType) -> Option<i16> {
    let is_shape = matches!(
        record_type,
        RecordType::Zone
            | RecordType::Picture
            | RecordType::Line
            | RecordType::Rectangle
            | RecordType::RoundRect
            | RecordType::Oval
            | RecordType::Arc
            | RecordType::Polygon
    );
    let from_end = match generation {
        Generation::ClarisWorks4 | Generation::ClarisWorks5 => 2,
        Generation::AppleWorks6 => 6,
        _ => return None,
    };
    if !is_shape {
        return None;
    }
    rec.i16_at(size.checked_sub(from_end)?)
}

#[cfg(test)]
#[path = "record_test.rs"]
mod tests;
