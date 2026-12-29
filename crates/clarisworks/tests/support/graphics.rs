//! Builds graphics group zones (`DSET` kind 0) for tests.
//!
//! Layout as in `docs/format/graphics.md`: a 20-byte zone start, a
//! 72-byte zone header (ending with the 42-byte page record), one record
//! per object, then the data blocks that follow the zone.
#![allow(dead_code, clippy::cast_possible_truncation, clippy::cast_sign_loss)]

/// Size of one object record for a generation byte.
pub fn record_size(generation: u8) -> usize {
    match generation {
        1 => 38,
        2 | 3 => 40,
        4 | 5 => 46,
        _ => 50,
    }
}

/// One object record.
pub struct RecordSpec {
    pub type_id: u8,
    pub zone_type: u8,
    /// top, left, bottom, right in points.
    pub bounds: [f32; 4],
    pub line_width: u8,
    pub line_color: u8,
    pub fill_color: u8,
    pub line_pattern: u8,
    pub fill_pattern: u8,
    /// Bytes after the common part (zone link, corners, angles).
    pub tail: Vec<u8>,
}

impl RecordSpec {
    pub fn new(type_id: u8, bounds: [f32; 4]) -> Self {
        RecordSpec {
            type_id,
            zone_type: 0,
            bounds,
            line_width: 1,
            line_color: 1,
            fill_color: 0,
            line_pattern: 2,
            fill_pattern: 2,
            tail: vec![],
        }
    }

    /// A link to another zone (text frame, group, spreadsheet …).
    pub fn zone_link(bounds: [f32; 4], zone_id: u16, sub_id: u16) -> Self {
        let mut spec = RecordSpec::new(1, bounds);
        spec.tail = [0u16, zone_id, 0, sub_id, 5, 0xffff]
            .iter()
            .flat_map(|v| v.to_be_bytes())
            .collect();
        spec
    }
}

fn fixed(value: f32) -> [u8; 4] {
    ((value * 256.0) as i32).to_be_bytes()
}

/// Serialises one record, zero-padded to the generation's record size.
pub fn record(generation: u8, spec: &RecordSpec) -> Vec<u8> {
    let mut out = vec![spec.type_id, 0, spec.zone_type, 0];
    for value in spec.bounds {
        out.extend_from_slice(&fixed(value));
    }
    out.extend_from_slice(&[spec.line_width, 0, spec.line_color, spec.fill_color]);
    if generation == 1 {
        out.extend_from_slice(&[spec.line_pattern, spec.fill_pattern]);
    } else {
        out.extend_from_slice(&[0, spec.line_pattern, 0, spec.fill_pattern]);
    }
    out.extend_from_slice(&[0, 0]); // ordering
    out.extend_from_slice(&spec.tail);
    out.resize(record_size(generation), 0);
    out
}

/// A graphics zone holding `records`; no data blocks after it.
pub fn graphics_zone(generation: u8, zone_id: u16, records: &[Vec<u8>]) -> Vec<u8> {
    let size = record_size(generation);
    let header_size = 72usize;
    let mut out = b"DSET".to_vec();
    out.extend_from_slice(&((12 + header_size + records.len() * size) as u32).to_be_bytes());
    for v in [
        records.len() as u16,
        0xffff,
        0,
        size as u16,
        header_size as u16,
        1,
    ] {
        out.extend_from_slice(&v.to_be_bytes());
    }
    let mut header = vec![0u8; header_size];
    header[2..4].copy_from_slice(&zone_id.to_be_bytes());
    out.extend_from_slice(&header);
    for record in records {
        out.extend_from_slice(record);
    }
    out
}

fn block(body: &[u8]) -> Vec<u8> {
    let mut out = (body.len() as u32).to_be_bytes().to_vec();
    out.extend_from_slice(body);
    out
}

/// The data that follows a zone: an empty group header, then `blocks`
/// (already length-prefixed) in object order.
pub fn group_data(blocks: &[Vec<u8>]) -> Vec<u8> {
    let mut out = vec![0, 0, 0, 0];
    for b in blocks {
        out.extend_from_slice(b);
    }
    out
}

/// A polygon block: 12-byte struct header, then 26-byte points (y, x,
/// two control points, flags) relative to the object's top-left corner.
pub fn polygon_block(points: &[(f32, f32)], smooth: bool) -> Vec<u8> {
    let mut body = Vec::new();
    for v in [points.len() as u16, 0xffff, 0, 26, 0, 1] {
        body.extend_from_slice(&v.to_be_bytes());
    }
    for &(x, y) in points {
        for _ in 0..3 {
            body.extend_from_slice(&fixed(y));
            body.extend_from_slice(&fixed(x));
        }
        let flags: u16 = if smooth { 0x8000 } else { 0 };
        body.extend_from_slice(&flags.to_be_bytes());
    }
    block(&body)
}

/// A picture block (the PICT data, length-prefixed) and its empty second block.
pub fn picture_blocks(pict: &[u8]) -> Vec<u8> {
    let mut out = block(pict);
    out.extend_from_slice(&[0, 0, 0, 0]);
    out
}
