//! Character runs: where a font, face and size change inside a text frame.

use crate::byte_reader::ByteReader;
use crate::style::{palette_color, Rgb};
use crate::Generation;
use serde::Serialize;

/// QuickDraw-style face bits (bold 1, italic 2, underline 4, …).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Face(pub u16);

impl Face {
    #[must_use]
    pub fn bold(self) -> bool {
        self.0 & 0x1 != 0
    }
    #[must_use]
    pub fn italic(self) -> bool {
        self.0 & 0x2 != 0
    }
    #[must_use]
    pub fn underline(self) -> bool {
        self.0 & 0x4 != 0
    }
    #[must_use]
    pub fn outline(self) -> bool {
        self.0 & 0x8 != 0
    }
    #[must_use]
    pub fn shadow(self) -> bool {
        self.0 & 0x10 != 0
    }
    #[must_use]
    pub fn strike_through(self) -> bool {
        self.0 & 0x80 != 0
    }
}

/// One run; it applies from `start` until the next run's start.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct CharRun {
    /// Byte position in the frame's text.
    pub start: u32,
    /// Font number (v1–3) or index into the font table (v4–6).
    pub font_id: u16,
    pub face: Face,
    /// Size in points.
    pub size: u8,
    /// From the colour index byte and the default palette (`style::colors`).
    pub color: Option<Rgb>,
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
        };
        if runs.last().is_some_and(|prev| run.start < prev.start) {
            return None;
        }
        runs.push(run);
    }
    Some(runs)
}
