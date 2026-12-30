//! The blocks that follow a graphics zone (libmwaw `readGroupData`,
//! `readGroupHeader`): a group header struct and its int lists, then, in
//! object order, the data of the objects that need some: polygon
//! vertices (1 block), pictures (PICT + extra block), charts (2 blocks,
//! 1 in generation 1; `chart`), old-style text boxes (1 block). Generation 6 adds
//! one empty block after every object.

use crate::byte_reader::ByteReader;
use crate::graphics::chart::parse_chart;
use crate::graphics::geometry::Point;
use crate::graphics::object::ObjectKind;
use crate::graphics::polygon::parse_polygon;
use crate::graphics::record::{Record, RecordType};
use crate::picture::parse_quicktime_record;
use crate::text_blocks::{read_block, Block};
use crate::Generation;

/// Old text boxes name their text zone at this offset of their block.
const OLD_TEXT_BOX_ZONE: usize = 14;
const OLD_TEXT_BOX_MIN: usize = 0x1a;

/// Fills polygon points, picture offsets and old text-box links in `records`
/// from the blocks starting at `start`; stops quietly at the first block
/// that does not validate.
pub fn read_group_data(reader: &ByteReader, start: usize, records: &mut [Record], generation: Generation) {
    let Some(mut at) = skip_group_header(reader, start) else {
        return;
    };
    let mut empty_block_seen = false;
    for record in records.iter_mut() {
        let needed = match record.record_type {
            RecordType::Polygon | RecordType::OldTextBox => 1,
            RecordType::Chart if generation == Generation::ClarisWorks1 => 1,
            RecordType::Picture | RecordType::Movie | RecordType::Chart => 2,
            RecordType::QuickTime => {
                let Some(next) = quicktime_record(reader, at, &mut empty_block_seen, record) else {
                    return;
                };
                at = next;
                0
            }
            _ => 0,
        };
        if needed > 0 {
            if reader.u32_at(at) == Some(0) && !empty_block_seen {
                empty_block_seen = true;
                at += 4;
            }
            let Some(first) = read_block(reader, at) else {
                return;
            };
            fill(record, &first, at + 4);
            at = first.next;
            if needed == 2 {
                let Some(second) = read_block(reader, at) else {
                    return;
                };
                if let ObjectKind::Chart(chart) = &mut record.object.kind {
                    *chart = parse_chart(first.body, Some(second.body), generation).map(Box::new);
                }
                at = second.next;
            }
        }
        if generation == Generation::AppleWorks6 && reader.u32_at(at) == Some(0) {
            at += 4;
        }
    }
}

fn fill(record: &mut Record, block: &Block, body_offset: usize) {
    let object = &mut record.object;
    let origin = Point {
        x: object.bounds.left,
        y: object.bounds.top,
    };
    match &mut object.kind {
        ObjectKind::Polygon { points, smooth, .. } => {
            if let Some(found) = parse_polygon(block.body, origin) {
                *smooth = found.iter().any(|p| p.smooth);
                *points = found;
            }
        }
        ObjectKind::Picture { data_offset } if block.body.len() >= 12 => *data_offset = Some(body_offset),
        ObjectKind::Zone { zone_id, .. } if record.record_type == RecordType::OldTextBox => {
            let body = ByteReader::new(block.body);
            if block.body.len() >= OLD_TEXT_BOX_MIN {
                *zone_id = body.u16_at(OLD_TEXT_BOX_ZONE).unwrap_or(0);
            }
        }
        _ => {}
    }
}

/// A QuickTime object's data is a `QTIM` record, not a block (libmwaw
/// `readGroupData` then `readQTimeData`), after at most one zero word; returns
/// the offset after it.
fn quicktime_record(
    reader: &ByteReader,
    at: usize,
    empty_block_seen: &mut bool,
    record: &mut Record,
) -> Option<usize> {
    let mut at = at;
    if reader.u32_at(at) == Some(0) && !*empty_block_seen {
        *empty_block_seen = true;
        at += 4;
    }
    let picture = parse_quicktime_record(reader, at)?;
    if let ObjectKind::QuickTime { data_offset } = &mut record.object.kind {
        *data_offset = Some(at);
    }
    Some(at + picture.data.len())
}

/// Skips the group header struct, its int lists and the optional second
/// lists; returns the offset of the first object block.
fn skip_group_header(reader: &ByteReader, start: usize) -> Option<usize> {
    let header = read_block(reader, start)?;
    if header.body.is_empty() {
        return Some(header.next);
    }
    let fields = ByteReader::new(header.body);
    let count = usize::from(fields.u16_at(0)?);
    let mut at = header.next;
    for _ in 0..count.max(1) {
        match read_block(reader, at) {
            Some(list) if list.body.is_empty() || is_int_list(&list) => at = list.next,
            _ => return Some(at),
        }
    }
    for _ in 0..count {
        match read_block(reader, at) {
            Some(list) if list.body.is_empty() || (list.body.len() > 12 && is_int_list(&list)) => {
                at = list.next;
            }
            _ => break,
        }
    }
    Some(at)
}

/// A struct block whose entries are 16-bit integers.
fn is_int_list(block: &Block) -> bool {
    ByteReader::new(block.body).u16_at(6) == Some(2)
}

#[cfg(test)]
#[path = "group_data_test.rs"]
mod tests;
