//! Glyph advances and line heights measured on AppleWorks's own prints (ADR 0046).
//!
//! `tools/emulator/metrics_specs.py` and `guest/metrics-documents.applescript` make synthetic
//! AppleWorks documents (every Mac Roman character repeated on its own line, per font, size
//! and style), AppleWorks prints them in the emulator, `glyph_advances.py` reads each
//! character's QuickDraw advance and the line height off the PostScript, and
//! `tools/emulator/metrics_table.py` packs them into `measured.bin` (facts about the fonts,
//! whole points; no font data). Format, all integers unsigned, little-endian:
//!
//! - `b"CWKM"`, version 1, first code, code count, font count (one byte each);
//! - per font: name length (one byte) and the Mac family name (ASCII);
//! - entry count (two bytes), then per entry: font index, size in points, style (bit 0
//!   bold, bit 1 italic), ascent and line height in points, then one advance in points per
//!   code from the first code on (255: not measured).

use super::MacFont;
use crate::layout::LineMetrics;
use std::collections::HashMap;
use std::sync::LazyLock;

/// An advance byte for a character that was not measured.
const UNMEASURED: u8 = 0xFF;

/// The packed table (`tools/emulator/metrics_table.py`).
static TABLE_BYTES: &[u8] = include_bytes!("measured.bin");

/// What AppleWorks measured for one font at one size and style.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MeasuredFace {
    /// Points from the top of a line to its baseline.
    pub ascent: u8,
    /// Points from one baseline to the next (single spacing).
    pub height: u8,
    /// First Mac Roman code in `advances`.
    first: u8,
    /// Whole-point advances, one per code from `first` on.
    advances: &'static [u8],
}

impl MeasuredFace {
    /// The QuickDraw advance of `ch` in points, when it is a measured Mac Roman character.
    #[must_use]
    pub fn advance(&self, ch: char) -> Option<f32> {
        let code = mac_roman_code(ch)?;
        let index = usize::from(code.checked_sub(self.first)?);
        let points = *self.advances.get(index)?;
        (points != UNMEASURED).then_some(f32::from(points))
    }

    /// The line's ascent and the rest of its height below the baseline (as descent).
    #[must_use]
    pub fn line_metrics(&self) -> LineMetrics {
        LineMetrics {
            ascent: f32::from(self.ascent),
            descent: f32::from(self.height.saturating_sub(self.ascent)),
            leading: 0.0,
        }
    }
}

/// The measured face of `font` at `size` points in the given style, if it was measured.
#[must_use]
pub fn measured_face(font: MacFont, size: u16, bold: bool, italic: bool) -> Option<MeasuredFace> {
    let size = u8::try_from(size).ok()?;
    let style = u8::from(bold) | (u8::from(italic) << 1);
    TABLE.get(&(font, size, style)).copied()
}

/// The table, parsed once; empty if the bundled bytes do not validate (tested).
static TABLE: LazyLock<HashMap<(MacFont, u8, u8), MeasuredFace>> =
    LazyLock::new(|| parse(TABLE_BYTES).unwrap_or_default());

/// Parses the packed table; `None` when it is malformed.
fn parse(bytes: &'static [u8]) -> Option<HashMap<(MacFont, u8, u8), MeasuredFace>> {
    let (header, mut rest) = bytes.split_at_checked(8)?;
    if &header[..5] != b"CWKM\x01" {
        return None;
    }
    let (first, codes, font_count) = (header[5], usize::from(header[6]), header[7]);
    let mut fonts = Vec::new();
    for _ in 0..font_count {
        let (&len, tail) = rest.split_first()?;
        let (name, tail) = tail.split_at_checked(usize::from(len))?;
        fonts.push(MacFont::from_name(std::str::from_utf8(name).ok()?));
        rest = tail;
    }
    let (count, mut rest) = rest.split_at_checked(2)?;
    let count = u16::from_le_bytes([count[0], count[1]]);
    let mut table = HashMap::new();
    for _ in 0..count {
        let (entry, tail) = rest.split_at_checked(5 + codes)?;
        rest = tail;
        let font = *fonts.get(usize::from(entry[0]))?;
        let face = MeasuredFace {
            ascent: entry[3],
            height: entry[4],
            first,
            advances: &entry[5..],
        };
        if let Some(font) = font {
            table.insert((font, entry[1], entry[2]), face);
        }
    }
    rest.is_empty().then_some(table)
}

/// The Mac Roman code of `ch` (codes 0x20 and up).
fn mac_roman_code(ch: char) -> Option<u8> {
    if (' '..='~').contains(&ch) {
        return u8::try_from(ch).ok();
    }
    MAC_ROMAN.get(&ch).copied()
}

/// Characters of Mac Roman codes 0x7F to 0xFF.
static MAC_ROMAN: LazyLock<HashMap<char, u8>> = LazyLock::new(|| {
    (0x7F..=0xFF_u8)
        .filter_map(|code| {
            let text = clarisworks::Encoding::MacRoman.decode(&[code]);
            let mut chars = text.chars();
            let ch = chars.next()?;
            chars.next().is_none().then_some((ch, code))
        })
        .collect()
});

#[cfg(test)]
#[path = "measured_test.rs"]
mod tests;
