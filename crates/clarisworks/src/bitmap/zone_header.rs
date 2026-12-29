//! The bitmap `DSET` zone header: zone kind, id and the stored size.

use crate::byte_reader::ByteReader;
use crate::Generation;

/// What the pixel decoder needs from the zone header.
pub struct ZoneHeader {
    pub zone_id: u16,
    pub width: u32,
    pub height: u32,
    /// First byte after the zone: the colour-map block starts here.
    pub zone_end: usize,
}

/// Field offsets inside a bitmap `DSET` zone, counted from its tag.
mod field {
    pub const SIZE: usize = 4;
    pub const CHILD_COUNT: usize = 8;
    pub const CHILD_SIZE: usize = 14;
    pub const HEADER_SIZE: usize = 16;
    pub const ZONE_KIND: usize = 20;
    pub const ZONE_ID: usize = 22;
    /// Rows then columns, each two less than the pixel size (versions 2–6).
    pub const ROWS: usize = 88;
    pub const COLUMNS: usize = 90;
}

const ZONE_KIND_BITMAP: u8 = 4;
/// Zone size = this + child count × child size + header size.
const FIXED_PART: usize = 12;
/// The stored size excludes a one-pixel border on each side.
const BORDER: u32 = 2;

/// Validates the header of a bitmap zone whose tag is at `offset`.
pub fn parse_zone_header(reader: &ByteReader, offset: usize, generation: Generation) -> Option<ZoneHeader> {
    // Version 1 keeps the size elsewhere (libmwaw); no corpus file shows it.
    if generation == Generation::ClarisWorks1 {
        return None;
    }
    let at = |field: usize| offset.checked_add(field);
    if reader.u8_at(at(field::ZONE_KIND)?)? != ZONE_KIND_BITMAP {
        return None;
    }
    let size = reader.u32_at(at(field::SIZE)?)? as usize;
    let children = usize::from(reader.u16_at(at(field::CHILD_COUNT)?)?);
    let child_size = usize::from(reader.u16_at(at(field::CHILD_SIZE)?)?);
    let header_size = usize::from(reader.u16_at(at(field::HEADER_SIZE)?)?);
    let expected = children
        .checked_mul(child_size)?
        .checked_add(header_size)?
        .checked_add(FIXED_PART)?;
    if size != expected || size < field::COLUMNS + 2 {
        return None;
    }
    let zone_end = at(8)?.checked_add(size)?;
    reader.slice(offset, zone_end - offset)?;
    let rows = positive(reader.u16_at(at(field::ROWS)?)?)?;
    let columns = positive(reader.u16_at(at(field::COLUMNS)?)?)?;
    Some(ZoneHeader {
        zone_id: reader.u16_at(at(field::ZONE_ID)?)?,
        width: columns + BORDER,
        height: rows + BORDER,
        zone_end,
    })
}

/// A signed 16-bit size field that must be above zero.
fn positive(raw: u16) -> Option<u32> {
    (1..=0x7fff).contains(&raw).then_some(u32::from(raw))
}
