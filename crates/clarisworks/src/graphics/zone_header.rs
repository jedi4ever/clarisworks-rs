//! The generic start of a non-text `DSET` zone: size, child-record count
//! and size, header size, zone kind and id (libmwaw `ClarisWksDocument::readDSET`).

use crate::byte_reader::ByteReader;

/// Field offsets counted from the `DSET` tag.
mod field {
    pub const SIZE: usize = 4;
    pub const RECORD_COUNT: usize = 8;
    pub const RECORD_SIZE: usize = 14;
    pub const HEADER_SIZE: usize = 16;
    pub const KIND: usize = 20;
    pub const ZONE_ID: usize = 22;
    /// Bytes from the size field's end to the zone header (fields 8..20).
    pub const FIXED_PART: usize = 12;
}

/// A validated zone start.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ZoneHeader {
    /// Offset of the `DSET` tag.
    pub offset: usize,
    /// Offset of the first byte after the zone.
    pub end: usize,
    pub kind: u8,
    pub zone_id: u16,
    pub record_count: usize,
    pub record_size: usize,
    /// Offset of the first object record (the records end the zone).
    pub records_start: usize,
}

/// Reads the zone start at `offset` when the stored sizes add up exactly:
/// size = 12 + header size + count × record size.
pub fn parse_zone_header(reader: &ByteReader, offset: usize) -> Option<ZoneHeader> {
    if reader.slice(offset, 4)? != b"DSET" {
        return None;
    }
    let at = |field: usize| offset.checked_add(field);
    let size = reader.u32_at(at(field::SIZE)?)? as usize;
    let end = at(8)?.checked_add(size)?;
    reader.slice(offset, end - offset)?;
    let record_count = usize::from(reader.u16_at(at(field::RECORD_COUNT)?)?);
    let record_size = usize::from(reader.u16_at(at(field::RECORD_SIZE)?)?);
    let header_size = usize::from(reader.u16_at(at(field::HEADER_SIZE)?)?);
    let records_len = record_count.checked_mul(record_size)?;
    if size != field::FIXED_PART + header_size + records_len || header_size < 4 {
        return None;
    }
    Some(ZoneHeader {
        offset,
        end,
        kind: reader.u8_at(at(field::KIND)?)?,
        zone_id: reader.u16_at(at(field::ZONE_ID)?)?,
        record_count,
        record_size,
        records_start: end - records_len,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn zone(count: u16, record_size: u16, header_size: u16) -> Vec<u8> {
        let size = 12 + u32::from(header_size) + u32::from(count) * u32::from(record_size);
        let mut out = b"DSET".to_vec();
        out.extend_from_slice(&size.to_be_bytes());
        for v in [count, 0xffff, 0, record_size, header_size, 1] {
            out.extend_from_slice(&v.to_be_bytes());
        }
        out.resize(8 + size as usize, 0);
        out[23] = 9; // zone id
        out
    }

    #[test]
    fn locates_the_records_at_the_end_of_the_zone() {
        let bytes = zone(2, 46, 72);
        let header = parse_zone_header(&ByteReader::new(&bytes), 0).unwrap();
        assert_eq!((header.zone_id, header.kind, header.record_count), (9, 0, 2));
        assert_eq!((header.records_start, header.end), (92, 184));
    }

    #[test]
    fn rejects_sizes_that_do_not_add_up_or_overrun() {
        let mut bytes = zone(1, 46, 72);
        bytes[7] += 2;
        bytes.extend_from_slice(&[0, 0]);
        assert!(parse_zone_header(&ByteReader::new(&bytes), 0).is_none());
        let bytes = zone(1, 46, 72);
        assert!(parse_zone_header(&ByteReader::new(&bytes[..bytes.len() - 1]), 0).is_none());
    }

    #[test]
    fn needs_the_dset_tag_and_a_four_byte_header() {
        let mut bytes = zone(1, 46, 72);
        bytes[0] = b'X';
        assert!(parse_zone_header(&ByteReader::new(&bytes), 0).is_none());
        assert!(parse_zone_header(&ByteReader::new(&zone(1, 46, 2)), 0).is_none());
    }
}
