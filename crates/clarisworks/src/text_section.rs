//! The section block of a text zone (after the text chunks): where each
//! section starts, its column count and its header/footer zones.
//! Facts: libmwaw `ClarisWksText::readTextSection`; see
//! `docs/format/graphics.md` ("Text zones as frames").

use crate::byte_reader::ByteReader;
use crate::text_blocks::read_block;
use crate::Generation;
use serde::Serialize;

/// One section of a text zone.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Default)]
pub struct TextSection {
    /// Character position where the section starts.
    pub position: u32,
    /// Page (0-based) where the section starts.
    pub first_page: i16,
    /// Number of columns.
    pub columns: u16,
    /// Width of each column in points (the first `columns` entries; up to
    /// [`MAX_SECTION_COLUMNS`]).
    pub column_widths: [u16; MAX_SECTION_COLUMNS],
    /// Space before each column in points (0 for the first).
    pub column_gaps: [i16; MAX_SECTION_COLUMNS],
    /// The section starts on a new page (else on a new line).
    pub starts_new_page: bool,
    /// The first page has no header or footer.
    pub has_title_page: bool,
    /// Keeps the previous section's header and footer.
    pub continuous_header_footer: bool,
    /// Zones of the header, left-page header, footer and left-page footer (0 = none).
    pub header_footer: [u16; 4],
}

/// Most columns a section stores widths for: the widths run from +14 up to the gaps at +32.
pub const MAX_SECTION_COLUMNS: usize = 9;

impl TextSection {
    /// `(width, gap before)` of each column in points, when the section has 1 to
    /// [`MAX_SECTION_COLUMNS`] columns of non-zero width; `None` otherwise.
    #[must_use]
    pub fn column_layout(&self) -> Option<Vec<(u16, i16)>> {
        let count = usize::from(self.columns);
        if !(1..=MAX_SECTION_COLUMNS).contains(&count) {
            return None;
        }
        let layout: Vec<(u16, i16)> = (0..count)
            .map(|i| (self.column_widths[i], self.column_gaps[i]))
            .collect();
        layout
            .iter()
            .all(|&(width, gap)| width > 0 && gap >= 0)
            .then_some(layout)
    }
}

const SECTION_RECORD_SIZE_V4: usize = 0x4e;
const SECTION_RECORD_MIN_OLD: usize = 60;
/// Field offsets inside a section record.
mod section {
    pub const FIRST_PAGE: usize = 4;
    pub const COLUMNS: usize = 12;
    pub const COLUMN_WIDTHS: usize = 14;
    pub const COLUMN_GAPS: usize = 32;
    pub const START: usize = 52;
    pub const TITLE_PAGE: usize = 56;
    pub const CONTINUOUS: usize = 58;
    pub const HEADER_FOOTER: usize = 62;
}

/// The sections stored at `offset` (right after the last text chunk);
/// empty when the block is empty, missing or does not validate.
#[must_use]
pub fn parse_text_sections(reader: &ByteReader, offset: usize, generation: Generation) -> Vec<TextSection> {
    parse_sections(reader, offset, generation).unwrap_or_default()
}

/// A struct block: count, …, record size, header size; generation 1 has none.
fn parse_sections(reader: &ByteReader, offset: usize, generation: Generation) -> Option<Vec<TextSection>> {
    if generation == Generation::ClarisWorks1 {
        return None;
    }
    let block = read_block(reader, offset)?;
    if block.body.is_empty() {
        return Some(vec![]);
    }
    let body = ByteReader::new(block.body);
    let count = usize::from(body.u16_at(0)?);
    let record_size = usize::from(body.u16_at(6)?);
    let header_size = usize::from(body.u16_at(8)?);
    let old = generation == Generation::ClarisWorks2To3;
    let size_ok = if old {
        record_size >= SECTION_RECORD_MIN_OLD
    } else {
        record_size == SECTION_RECORD_SIZE_V4
    };
    if !size_ok || 12 + header_size + count.checked_mul(record_size)? != block.body.len() {
        return None;
    }
    (0..count)
        .map(|i| parse_section(&body, 12 + header_size + i * record_size, record_size))
        .collect()
}

/// Generation 2–3 records may be shorter; their header/footer ids are then unknown.
fn parse_section(body: &ByteReader, at: usize, record_size: usize) -> Option<TextSection> {
    let mut header_footer = [0u16; 4];
    if record_size >= section::HEADER_FOOTER + 16 {
        for (i, id) in header_footer.iter_mut().enumerate() {
            let raw = body.i32_at(at + section::HEADER_FOOTER + 4 * i)?;
            *id = u16::try_from(raw).unwrap_or(0);
        }
    }
    let mut column_widths = [0u16; MAX_SECTION_COLUMNS];
    let mut column_gaps = [0i16; MAX_SECTION_COLUMNS];
    for i in 0..MAX_SECTION_COLUMNS {
        column_widths[i] = body.u16_at(at + section::COLUMN_WIDTHS + 2 * i)?;
        column_gaps[i] = body.i16_at(at + section::COLUMN_GAPS + 2 * i)?;
    }
    Some(TextSection {
        position: body.u32_at(at)?,
        column_widths,
        column_gaps,
        starts_new_page: body.u16_at(at + section::START)? & 3 != 0,
        first_page: body.i16_at(at + section::FIRST_PAGE)?,
        columns: body.u16_at(at + section::COLUMNS)?,
        has_title_page: body.u16_at(at + section::TITLE_PAGE)? & 1 != 0,
        continuous_header_footer: body.u16_at(at + section::CONTINUOUS)? & 0x100 != 0,
        header_footer,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_section_columns_and_header_footer_zones() {
        let mut section = vec![0, 0, 0, 0x5a, 0, 1, 0xff, 0xff, 0, 0, 0, 0x4e, 0, 0, 0, 1];
        section.resize(4 + 12 + 0x4e, 0);
        let record = 4 + 12;
        section[record + 12..record + 14].copy_from_slice(&[0, 2]);
        // Two columns of 228 points, 12 points apart; starts on a new page.
        section[record + 14..record + 18].copy_from_slice(&[0, 228, 0, 228]);
        section[record + 34..record + 36].copy_from_slice(&[0, 12]);
        section[record + 53] = 1;
        section[record + 70..record + 74].copy_from_slice(&[0, 0, 0, 7]);
        let reader = ByteReader::new(&section);
        let sections = parse_text_sections(&reader, 0, Generation::ClarisWorks5);
        assert_eq!(
            (sections[0].columns, sections[0].header_footer),
            (2, [0, 0, 7, 0])
        );
        assert_eq!(sections[0].column_layout(), Some(vec![(228, 0), (228, 12)]));
        assert!(sections[0].starts_new_page);
        let mut odd = sections[0];
        odd.columns = 10;
        assert_eq!(odd.column_layout(), None);
        odd.columns = 3;
        assert_eq!(odd.column_layout(), None, "a zero-width column");
        assert_eq!(
            parse_text_sections(&reader, 0, Generation::ClarisWorks1),
            Vec::<TextSection>::new()
        );
        for len in 0..section.len() {
            let cut = ByteReader::new(&section[..len]);
            assert_eq!(
                parse_text_sections(&cut, 0, Generation::ClarisWorks5),
                Vec::<TextSection>::new()
            );
        }
    }
}
