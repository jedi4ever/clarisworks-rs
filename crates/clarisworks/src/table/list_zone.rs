//! The generic list zone: a 32-bit length, then a 12-byte header (entry
//! count, type, entry size, header size), then fixed-size entries.
//! Source: libmwaw `ClarisWksStruct::Struct::readHeader`; OFV "12-byte header".

use crate::byte_reader::ByteReader;

/// A validated list zone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ListZone {
    /// File offset of the length word.
    pub offset: usize,
    pub count: usize,
    pub entry_size: usize,
    /// File offset of the first entry.
    pub entries: usize,
    /// Offset of the byte after the zone.
    pub end: usize,
}

const HEADER: usize = 12;

/// Reads the list zone at `offset`. A zero length is an empty zone. The
/// header, extra header bytes and entries must fill the length exactly.
pub fn parse_list_zone(reader: &ByteReader, offset: usize) -> Option<ListZone> {
    let len = reader.u32_at(offset)? as usize;
    let body = offset.checked_add(4)?;
    let end = body.checked_add(len)?;
    reader.slice(body, len)?;
    if len == 0 {
        return Some(ListZone {
            offset,
            count: 0,
            entry_size: 0,
            entries: end,
            end,
        });
    }
    let count = usize::from(reader.u16_at(body)?);
    let entry_size = usize::from(reader.u16_at(body + 6)?);
    let header_size = usize::from(reader.u16_at(body + 8)?);
    let expected = HEADER + header_size + count * entry_size;
    if len < HEADER || expected != len {
        return None;
    }
    Some(ListZone {
        offset,
        count,
        entry_size,
        entries: body + HEADER + header_size,
        end,
    })
}

#[cfg(test)]
mod tests {
    use super::parse_list_zone;
    use crate::byte_reader::ByteReader;

    #[test]
    fn reads_entries_and_rejects_a_wrong_length() {
        let mut bytes = vec![0, 0, 0, 16, 0, 2, 0xff, 0xff, 0, 0, 0, 2, 0, 0, 0, 1];
        bytes.extend_from_slice(&[0, 9, 0, 8]);
        let zone = parse_list_zone(&ByteReader::new(&bytes), 0).unwrap();
        assert_eq!(
            (zone.count, zone.entry_size, zone.entries, zone.end),
            (2, 2, 16, 20)
        );
        bytes[3] = 17;
        bytes.push(0);
        assert!(parse_list_zone(&ByteReader::new(&bytes), 0).is_none());
        assert_eq!(parse_list_zone(&ByteReader::new(&[0; 4]), 0).unwrap().count, 0);
    }
}
