//! Character styles: the `CHAR` list of the v4–6 style zone. A style definition's font word
//! (+18) indexes it; spreadsheet cells get their font this way.
//!
//! Records are 20 bytes: a word, six words (not decoded), the font id (index into the font
//! table), the face bits (as in character runs), the size in points and a colour index into
//! the palette. Source: libmwaw `ClarisWksStyleManager::readStyleFonts` / `readFont`; corpus:
//! 20-byte records in all 332 v4–6 files.

use super::palette_color;
use crate::byte_reader::ByteReader;
use crate::{CharRun, Face, Generation};

/// Shortest record read.
const MIN_RECORD: usize = 20;

/// The list as runs (start 0); empty when a record is too short (ids are positions).
#[must_use]
pub fn parse_char_styles(list: &super::RecordList, generation: Generation) -> Vec<CharRun> {
    list.records
        .iter()
        .map(|record| {
            if record.len() < MIN_RECORD {
                return None;
            }
            let r = ByteReader::new(record);
            Some(CharRun {
                start: 0,
                font_id: r.u16_at(14)?,
                face: Face(r.u16_at(16)?),
                size: r.u8_at(18)?,
                color: palette_color(generation, r.u8_at(19)?),
                line_face: 0,
            })
        })
        .collect::<Option<Vec<_>>>()
        .unwrap_or_default()
}
