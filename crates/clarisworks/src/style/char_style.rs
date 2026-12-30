//! Character styles: the `CHAR` list of the v4–6 style zone. A style definition's font word
//! (+18) indexes it; spreadsheet cells, database fields and text runs whose own font id is
//! unusable get their font this way.
//!
//! Records are 20 bytes (`docs/format/styles.md`, Character styles):
//!
//! | Offset | Field |
//! |---|---|
//! | 0 | i16, -1 in 4,823 of 6,267 public records (not decoded) |
//! | 2 | i16: -1 marks a free slot (1,026 records, never referenced) |
//! | 4 | i16 reference count: the style definitions naming this record (5,240 of 5,241 live ones) |
//! | 6 | i16, not decoded |
//! | 8 | u16 mask of what the style sets over its parent ([`CharStyle::defined`]) |
//! | 10, 12 | two words, not decoded (+12 is mostly the complement of +8 or 0xffff) |
//! | 14 | font id (index into the font table) |
//! | 16 | face bits (as in character runs) |
//! | 18 | size in points |
//! | 19 | colour index into the palette |
//!
//! Sources: libmwaw `ClarisWksStyleManager::readStyleFonts` / `readFont` (font, face, size,
//! colour); the rest from the public corpus (all 332 v4–6 files have 20-byte records).

use super::palette_color;
use crate::byte_reader::ByteReader;
use crate::{CharRun, Face, Generation};
use serde::Serialize;

/// Shortest record read.
const MIN_RECORD: usize = 20;

/// Mask bit: the style sets the font.
pub const SETS_FONT: u16 = 0x1;
/// Mask bit: the style sets some face bits (with one of the face bits below).
pub const SETS_FACE: u16 = 0x2;
/// Mask bit: the style sets the size.
pub const SETS_SIZE: u16 = 0x4;
/// Mask bit: the style sets the colour.
pub const SETS_COLOR: u16 = 0x8;
/// Mask bit: the style sets bold.
pub const SETS_BOLD: u16 = 0x10;
/// Mask bit: the style sets italic.
pub const SETS_ITALIC: u16 = 0x20;
/// Mask bit: the style sets underline.
pub const SETS_UNDERLINE: u16 = 0x40;

/// One record of the `CHAR` list.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct CharStyle {
    /// The font, face, size and colour (as a run starting at 0, without a style reference).
    pub font: CharRun,
    /// What the style sets over the style it is based on: [`SETS_FONT`], [`SETS_FACE`],
    /// [`SETS_SIZE`], [`SETS_COLOR`], [`SETS_BOLD`], [`SETS_ITALIC`], [`SETS_UNDERLINE`]
    /// (higher bits go with rarer face bits); 0xffff for the root style.
    pub defined: u16,
    /// How many style definitions name this record.
    pub uses: i16,
    /// False for a free slot of the list (+2 is -1).
    pub in_use: bool,
}

impl CharStyle {
    /// The style sets every attribute in `bits` (one of the `SETS_*` masks or several).
    #[must_use]
    pub fn sets(&self, bits: u16) -> bool {
        self.defined & bits == bits
    }
}

/// The list in order; empty when a record is too short (ids are positions).
#[must_use]
pub fn parse_char_styles(list: &super::RecordList, generation: Generation) -> Vec<CharStyle> {
    list.records
        .iter()
        .map(|record| parse_char_style(record, generation))
        .collect::<Option<Vec<_>>>()
        .unwrap_or_default()
}

fn parse_char_style(record: &[u8], generation: Generation) -> Option<CharStyle> {
    if record.len() < MIN_RECORD {
        return None;
    }
    let r = ByteReader::new(record);
    let word = |at: usize| r.u16_at(at).map(|v| i16::from_be_bytes(v.to_be_bytes()));
    Some(CharStyle {
        font: CharRun {
            start: 0,
            font_id: r.u16_at(14)?,
            face: Face(r.u16_at(16)?),
            size: r.u8_at(18)?,
            color: palette_color(generation, r.u8_at(19)?),
            line_face: 0,
            style: None,
        },
        defined: r.u16_at(8)?,
        uses: word(4)?,
        in_use: word(2)? != -1,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record(slot: i16, uses: i16, defined: u16, font: u16, face: u16, size: u8) -> Vec<u8> {
        let mut out = vec![0xff, 0xff];
        for v in [slot, uses, 0] {
            out.extend(v.to_be_bytes());
        }
        out.extend(defined.to_be_bytes());
        out.extend([0, 1]);
        out.extend((!defined).to_be_bytes());
        out.extend(font.to_be_bytes());
        out.extend(face.to_be_bytes());
        out.extend([size, 1]);
        out
    }

    #[test]
    fn reads_font_mask_uses_and_free_slots() {
        let bold = parse_char_style(&record(0, 2, 0x16, 3, 1, 14), Generation::ClarisWorks5).expect("record");
        assert_eq!(
            (bold.font.font_id, bold.font.face, bold.font.size),
            (3, Face(1), 14)
        );
        assert!(bold.sets(SETS_BOLD | SETS_FACE | SETS_SIZE) && !bold.sets(SETS_FONT));
        assert_eq!((bold.uses, bold.in_use), (2, true));
        let free = parse_char_style(&record(-1, -1, 0, 0, 0, 12), Generation::ClarisWorks5).expect("record");
        assert!(!free.in_use);
    }

    #[test]
    fn short_records_are_refused() {
        let full = record(0, 1, 5, 0, 0, 12);
        for len in 0..full.len() {
            assert!(parse_char_style(&full[..len], Generation::AppleWorks6).is_none());
        }
    }
}
