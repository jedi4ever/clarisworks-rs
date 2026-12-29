//! Graphic styles of the `GRPH` list in the style zone: line and fill of cells and
//! other styled things, referenced from a style definition (`StyleDef::graphic_id`).
//!
//! | Offset | Size | Field |
//! |---|---|---|
//! | 0 | 6 | three ids |
//! | 6 | 4 | two dimensions |
//! | 10 | 1 | line width |
//! | 11 | 1 | flags |
//! | 12 | 1 | line colour (palette index) |
//! | 13 | 1 | fill colour (palette index) |
//! | 14 | 2 | line pattern (1 none, 2 solid) |
//! | 16 | 2 | fill pattern (1 none, 2 solid) |
//!
//! Records are 24 bytes in v4, 28 from v5. Source: libmwaw
//! `ClarisWksStyleManager::readGraphStyles`; corpus: see `docs/format/tables.md`.

use crate::byte_reader::ByteReader;
use crate::graphics::pattern_coverage;
use crate::{palette_color, Generation, Rgb};
use serde::Serialize;

/// Shortest `GRPH` record.
const MIN_RECORD: usize = 24;
/// Pattern ids are 1..=64 (0 means a plain colour).
const MAX_PATTERN: i16 = 64;

/// One `GRPH` record.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct GraphStyle {
    /// Line width in points.
    pub line_width: u8,
    /// Palette index of the line colour.
    pub line_color_index: u8,
    /// Palette index of the fill colour.
    pub fill_color_index: u8,
    /// Line pattern id (1..=64, 0 = plain colour).
    pub line_pattern: i16,
    /// Fill pattern id (1..=64, 0 = plain colour).
    pub fill_pattern: i16,
}

impl GraphStyle {
    /// The fill as it looks on screen: `None` for no fill (pattern 1) or an unknown colour.
    #[must_use]
    pub fn fill(&self, generation: Generation) -> Option<Rgb> {
        paint(generation, self.fill_color_index, self.fill_pattern)
    }

    /// The line colour, `None` when no line is drawn.
    #[must_use]
    pub fn line(&self, generation: Generation) -> Option<Rgb> {
        (self.line_width > 0)
            .then(|| paint(generation, self.line_color_index, self.line_pattern))
            .flatten()
    }
}

fn paint(generation: Generation, color: u8, pattern: i16) -> Option<Rgb> {
    if pattern == 1 {
        return None;
    }
    let color = palette_color(generation, color)?;
    let share = u8::try_from(pattern)
        .ok()
        .filter(|&p| p > 0)
        .and_then(pattern_coverage);
    Some(share.map_or(color, |share| color.on_white(share)))
}

/// One record; `None` when it is short or its patterns are out of range.
#[must_use]
pub fn parse_graph_style(record: &[u8]) -> Option<GraphStyle> {
    if record.len() < MIN_RECORD {
        return None;
    }
    let r = ByteReader::new(record);
    let style = GraphStyle {
        line_width: r.u8_at(10)?,
        line_color_index: r.u8_at(12)?,
        fill_color_index: r.u8_at(13)?,
        line_pattern: r.i16_at(14)?,
        fill_pattern: r.i16_at(16)?,
    };
    let valid = |p: i16| (0..=MAX_PATTERN).contains(&p);
    (valid(style.line_pattern) && valid(style.fill_pattern)).then_some(style)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record(fill_color: u8, fill_pattern: i16) -> Vec<u8> {
        let mut out = vec![0u8; 28];
        out[10] = 1;
        out[12] = 1;
        out[13] = fill_color;
        out[14..16].copy_from_slice(&2i16.to_be_bytes());
        out[16..18].copy_from_slice(&fill_pattern.to_be_bytes());
        out
    }

    #[test]
    fn reads_the_fill_and_line() {
        let style = parse_graph_style(&record(6, 2)).unwrap();
        assert_eq!(
            style.fill(Generation::AppleWorks6),
            palette_color(Generation::AppleWorks6, 6)
        );
        assert_eq!(
            style.line(Generation::AppleWorks6),
            palette_color(Generation::AppleWorks6, 1)
        );
    }

    #[test]
    fn pattern_1_is_no_fill_and_bad_patterns_are_rejected() {
        let none = parse_graph_style(&record(6, 1)).unwrap();
        assert_eq!(none.fill(Generation::AppleWorks6), None);
        assert!(parse_graph_style(&record(6, 300)).is_none());
        assert!(parse_graph_style(&record(6, 2)[..20]).is_none());
    }
}
