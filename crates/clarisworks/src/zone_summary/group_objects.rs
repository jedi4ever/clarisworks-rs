//! The object records of a graphics group: the last N × record-size
//! bytes of the zone. Only the type byte and, for zone objects, the
//! referenced zone id are read (libmwaw `ClarisWksGraph::readGroupZone`,
//! `readGroupDef`).

use crate::byte_reader::ByteReader;
use crate::Generation;
use serde::Serialize;

/// One object of a graphics group.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum GroupObject {
    /// Shows another zone: a text box, a nested group, a bitmap, a spreadsheet…
    Zone {
        zone_id: u16,
    },
    /// Line, rectangle, rounded rectangle, oval, arc or polygon.
    Shape,
    /// A `QuickDraw` picture, movie or `QuickTime` object.
    Picture,
    Chart,
    /// A database field box.
    DataBox,
    /// Any other type byte.
    Other(u8),
}

mod field {
    pub const RECORD_COUNT: usize = 8;
    pub const RECORD_SIZE: usize = 14;
    pub const HEADER_SIZE: usize = 16;
    /// Bytes of the zone size covered by neither the header nor the records.
    pub const FIXED: usize = 12;
}

/// Where a zone object stores the referenced id: after the type bytes,
/// the box and the style bytes (v1 has one pattern byte less).
fn zone_id_offset(generation: Generation) -> usize {
    match generation {
        Generation::ClarisWorks1 => 30,
        _ => 32,
    }
}

fn object_kind(type_byte: u8, generation: Generation) -> GroupObject {
    let v1 = generation == Generation::ClarisWorks1;
    match (type_byte, v1) {
        (1, _) => GroupObject::Zone { zone_id: 0 },
        (4..=9, true) | (2..=7, false) => GroupObject::Shape,
        (11, true) | (8 | 14 | 18, false) => GroupObject::Picture,
        (12, true) | (9, false) => GroupObject::Chart,
        (13, true) | (10, false) => GroupObject::DataBox,
        (other, _) => GroupObject::Other(other),
    }
}

/// The objects of the group at `offset` (zone size `size`); `None` when
/// the header size plus N records does not equal the zone size − 12.
pub fn read(
    reader: &ByteReader,
    offset: usize,
    size: usize,
    generation: Generation,
) -> Option<Vec<GroupObject>> {
    let count = usize::from(reader.u16_at(offset.checked_add(field::RECORD_COUNT)?)?);
    let record_size = usize::from(reader.u16_at(offset + field::RECORD_SIZE)?);
    let header_size = usize::from(reader.u16_at(offset + field::HEADER_SIZE)?);
    let records = count.checked_mul(record_size)?;
    let id_at = zone_id_offset(generation);
    if size.checked_sub(field::FIXED)? != records.checked_add(header_size)? || record_size < id_at + 2 {
        return None;
    }
    let first = offset + 8 + size - records;
    let mut objects = Vec::with_capacity(count);
    for index in 0..count {
        let record = first + index * record_size;
        let object = match object_kind(reader.u8_at(record)?, generation) {
            GroupObject::Zone { .. } => GroupObject::Zone {
                zone_id: reader.u16_at(record + id_at)?,
            },
            other => other,
        };
        objects.push(object);
    }
    Some(objects)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn group(types: &[(u8, u16)]) -> Vec<u8> {
        let (record_size, header_size) = (40u16, 20u16);
        let count = u16::try_from(types.len()).unwrap();
        let mut out = vec![0u8; 8 + 12 + usize::from(header_size)];
        out[8..10].copy_from_slice(&count.to_be_bytes());
        out[14..16].copy_from_slice(&record_size.to_be_bytes());
        out[16..18].copy_from_slice(&header_size.to_be_bytes());
        for &(kind, id) in types {
            let mut record = vec![0u8; usize::from(record_size)];
            record[0] = kind;
            record[32..34].copy_from_slice(&id.to_be_bytes());
            out.extend_from_slice(&record);
        }
        out
    }

    #[test]
    fn reads_object_types_and_zone_references() {
        let bytes = group(&[(8, 0), (1, 4), (3, 0), (42, 0)]);
        let size = bytes.len() - 8;
        let objects = read(&ByteReader::new(&bytes), 0, size, Generation::ClarisWorks5).unwrap();
        let expected = [
            GroupObject::Picture,
            GroupObject::Zone { zone_id: 4 },
            GroupObject::Shape,
            GroupObject::Other(42),
        ];
        assert_eq!(objects, expected);
    }

    #[test]
    fn rejects_sizes_that_do_not_add_up() {
        let bytes = group(&[(1, 4)]);
        let size = bytes.len() - 8;
        assert!(read(&ByteReader::new(&bytes), 0, size + 2, Generation::ClarisWorks5).is_none());
    }
}
