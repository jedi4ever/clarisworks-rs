//! Character runs: where a font, face and size change inside a text frame.

use crate::byte_reader::ByteReader;
use crate::style::{palette_color, Rgb};
use crate::Generation;
use serde::Serialize;

/// QuickDraw-style face bits (bold 1, italic 2, underline 4, …).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Face(pub u16);

impl Face {
    /// Bold (bit 0x1).
    #[must_use]
    pub fn bold(self) -> bool {
        self.0 & 0x1 != 0
    }
    /// Italic (bit 0x2).
    #[must_use]
    pub fn italic(self) -> bool {
        self.0 & 0x2 != 0
    }
    /// Underline (bit 0x4).
    #[must_use]
    pub fn underline(self) -> bool {
        self.0 & 0x4 != 0
    }
    /// Hollow letters (QuickDraw outline, bit 0x8).
    #[must_use]
    pub fn outline(self) -> bool {
        self.0 & 0x8 != 0
    }
    /// Drop shadow (QuickDraw shadow, bit 0x10).
    #[must_use]
    pub fn shadow(self) -> bool {
        self.0 & 0x10 != 0
    }
    /// Letters one point closer (QuickDraw condense).
    #[must_use]
    pub fn condensed(self) -> bool {
        self.0 & 0x20 != 0
    }
    /// Letters one point further apart (QuickDraw extend).
    #[must_use]
    pub fn extended(self) -> bool {
        self.0 & 0x40 != 0
    }
    /// Struck through (bit 0x80).
    #[must_use]
    pub fn strike_through(self) -> bool {
        self.0 & 0x80 != 0
    }
    /// Two underline bars (bit 0x2000).
    #[must_use]
    pub fn double_underline(self) -> bool {
        self.0 & 0x2000 != 0
    }
}

/// One run; it applies from `start` until the next run's start.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct CharRun {
    /// Byte position in the frame's text.
    pub start: u32,
    /// Font number (v1–3) or index into the font table (v4–6).
    pub font_id: u16,
    /// Bold, italic, underline and the other face bits.
    pub face: Face,
    /// Size in points.
    pub size: u8,
    /// From the colour index byte and the default palette (`style::colors`).
    pub color: Option<Rgb>,
    /// The second face word of AppleWorks 6 runs (+12): 0x1 underline, 0x2 double
    /// underline, 0x20 strike-through; 0 in earlier generations.
    pub line_face: u16,
}

impl CharRun {
    /// Underlined by either face word (a double underline counts too).
    #[must_use]
    pub fn underline(&self) -> bool {
        self.face.underline() || self.double_underline() || self.line_face & 0x1 != 0
    }

    /// Two underline bars, by either face word.
    #[must_use]
    pub fn double_underline(&self) -> bool {
        self.face.double_underline() || self.line_face & 0x2 != 0
    }

    /// Struck through by either face word.
    #[must_use]
    pub fn strike_through(&self) -> bool {
        self.face.strike_through() || self.line_face & 0x20 != 0
    }
}

/// Bytes per run entry for each generation.
pub fn entry_size(generation: Generation) -> usize {
    match generation {
        Generation::ClarisWorks1 | Generation::ClarisWorks2To3 => 10,
        Generation::ClarisWorks4 | Generation::ClarisWorks5 => 12,
        Generation::AppleWorks6 => 18,
    }
}

/// Decodes a run block body. Returns `None` when the size or the run
/// order does not fit, as libmwaw does (`ClarisWksText::readFonts`).
pub fn parse_runs(body: &[u8], generation: Generation) -> Option<Vec<CharRun>> {
    let size = entry_size(generation);
    if !body.len().is_multiple_of(size) {
        return None;
    }
    let reader = ByteReader::new(body);
    let mut runs: Vec<CharRun> = Vec::with_capacity(body.len() / size);
    for offset in (0..body.len()).step_by(size) {
        let run = CharRun {
            start: reader.u32_at(offset)?,
            font_id: reader.u16_at(offset + 4)?,
            face: Face(reader.u16_at(offset + 6)?),
            size: reader.u8_at(offset + 8)?,
            color: palette_color(generation, reader.u8_at(offset + 9)?),
            line_face: if size >= 14 {
                reader.u16_at(offset + 12)?
            } else {
                0
            },
        };
        if runs.last().is_some_and(|prev| run.start < prev.start) {
            return None;
        }
        runs.push(run);
    }
    Some(runs)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v6_run(face: u16, line_face: u16) -> Vec<u8> {
        let mut entry = vec![0, 0, 0, 0, 0, 1];
        entry.extend(face.to_be_bytes());
        entry.extend([12, 0, 0, 0]);
        entry.extend(line_face.to_be_bytes());
        entry.extend([0; 4]);
        entry
    }

    #[test]
    fn reads_the_second_face_word_of_appleworks_6_runs() {
        let runs = parse_runs(&v6_run(0, 0x22), Generation::AppleWorks6).expect("one run");
        assert_eq!(runs[0].line_face, 0x22);
        assert!(runs[0].double_underline() && runs[0].underline() && runs[0].strike_through());
        let plain = parse_runs(&v6_run(0x60, 0), Generation::AppleWorks6).expect("one run");
        assert!(!plain[0].underline() && !plain[0].strike_through());
        assert!(plain[0].face.condensed() && plain[0].face.extended());
    }

    #[test]
    fn face_bit_0x2000_is_a_double_underline() {
        let runs = parse_runs(&v6_run(0x2000, 0), Generation::AppleWorks6).expect("one run");
        assert!(runs[0].double_underline() && runs[0].underline());
    }

    #[test]
    fn earlier_generations_have_no_second_face_word() {
        let entry = [0, 0, 0, 0, 0, 1, 0, 4, 12, 0, 0xff, 0xff];
        let runs = parse_runs(&entry, Generation::ClarisWorks5).expect("one run");
        assert_eq!(runs[0].line_face, 0);
        assert!(runs[0].underline() && !runs[0].double_underline());
    }
}
