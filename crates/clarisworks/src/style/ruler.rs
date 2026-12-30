//! Rulers: the paragraph formats (alignment, indents, spacing, tabs).
//!
//! A ruler record is 92 bytes (v1), 96 (v2–3) or 108 (v4–6, which start
//! with 12 extra bytes: list label type and level among them). The common
//! part: use count i16, alignment/line-spacing word, first-line, left and
//! right indents (i16 points), v2+ space before/after (u8 points, each
//! followed by a display-unit byte), an unknown byte, the tab count, and
//! four bytes per tab: position i16, flags, decimal character. Source:
//! libmwaw `ClarisWksText::readParagraph`; layout in `docs/format/styles.md`.

use crate::byte_reader::ByteReader;
use crate::Generation;
use serde::Serialize;

/// Paragraph alignment.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Alignment {
    /// Flush left.
    Left,
    /// Centred.
    Center,
    /// Flush right.
    Right,
    /// Justified.
    Justify,
}

/// Distance between lines.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub enum LineSpacing {
    /// A multiple of the line height: 1.0 single, 1.5, 2.0 double, …
    Proportional(f32),
    /// A fixed distance in points.
    Points(f32),
}

/// How text lines up at a tab stop.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum TabAlignment {
    /// Text starts at the stop.
    Left,
    /// Text centres on the stop.
    Center,
    /// Text ends at the stop.
    Right,
    /// The decimal character lines up with the stop.
    Decimal,
}

/// One tab stop.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct TabStop {
    /// Points from the left edge of the text area.
    pub position: f32,
    /// How text lines up at the stop.
    pub alignment: TabAlignment,
    /// Fill character before the stop (`.`, `-` or `_`), v2+ only.
    pub leader: Option<u8>,
    /// The character a decimal tab aligns on (0 when unset).
    pub decimal_char: u8,
}

/// A paragraph format. Distances are in points as stored; libmwaw subtracts
/// 28 pt from the right indent on output, which is not applied here.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Ruler {
    /// Paragraph alignment.
    pub alignment: Alignment,
    /// Left indent in points.
    pub left_indent: f32,
    /// Right indent in points.
    pub right_indent: f32,
    /// Relative to `left_indent`; negative for a hanging indent.
    pub first_line_indent: f32,
    /// `None` when the stored unit is not one ClarisWorks defines.
    pub line_spacing: Option<LineSpacing>,
    /// Space above the paragraph in points.
    pub space_before: f32,
    /// Space below the paragraph in points.
    pub space_after: f32,
    /// Tab stops, left to right.
    pub tabs: Vec<TabStop>,
    /// List label and outline level (v4–6 rulers with a label).
    pub list: Option<super::list_label::ListLabel>,
}

/// Record size of a ruler for each generation.
#[must_use]
pub fn ruler_size(generation: Generation) -> usize {
    match generation {
        Generation::ClarisWorks1 => 92,
        Generation::ClarisWorks2To3 => 96,
        _ => 108,
    }
}

/// Decodes one ruler record of exactly [`ruler_size`] bytes.
#[must_use]
pub fn parse_ruler(record: &[u8], generation: Generation) -> Option<Ruler> {
    if record.len() != ruler_size(generation) {
        return None;
    }
    let v1 = generation == Generation::ClarisWorks1;
    let v6 = generation == Generation::AppleWorks6;
    let base = if record.len() == 108 { 12 } else { 0 };
    let r = ByteReader::new(record);
    let word = r.u16_at(base + 2)?;
    let alignment = match if v6 { (word >> 13) & 3 } else { word >> 14 } {
        0 => Alignment::Left,
        1 => Alignment::Center,
        2 => Alignment::Right,
        _ => Alignment::Justify,
    };
    let indent = |i: usize| i16_at(&r, base + 4 + 2 * i).map(f32::from);
    let (first_line_indent, left_indent, right_indent) = (indent(0)?, indent(1)?, indent(2)?);
    let (space_before, space_after, mut at) = if v1 {
        (0.0, 0.0, base + 10)
    } else {
        (
            f32::from(r.u8_at(base + 10)?),
            f32::from(r.u8_at(base + 12)?),
            base + 14,
        )
    };
    at += 1; // unknown byte
    let tab_count = usize::from(r.u8_at(at)?);
    at += 1;
    let mut tabs = Vec::new();
    // A count that overruns the record (0xff in some v1–2 files) means no tabs.
    if at + tab_count * 4 <= record.len() {
        for i in 0..tab_count {
            tabs.push(tab_stop(&r, at + i * 4, generation)?);
        }
    }
    Some(Ruler {
        alignment,
        left_indent,
        right_indent,
        first_line_indent,
        line_spacing: line_spacing(word, v1, v6),
        space_before,
        space_after,
        tabs,
        list: super::list_label::read_list_label(record),
    })
}

/// v1: low byte = value, bit 0x2000 = points. v2+: low three bits = unit
/// (0 proportional in half lines; 1–6 a length unit such as inch, point or pica, the value
/// always in points: AppleWorks 6 saves "0.5 in" as 36, ADR 0057), the rest the value.
fn line_spacing(word: u16, v1: bool, v6: bool) -> Option<LineSpacing> {
    let (value, in_points) = if v1 {
        (word & 0xff, word & 0x2000 != 0)
    } else {
        let bits = word & if v6 { 0x9fff } else { 0x3fff };
        match bits & 7 {
            0 if bits >> 3 <= 18 => (bits >> 3, false),
            1..=6 if bits >> 3 <= 512 => (bits >> 3, true),
            _ => return None,
        }
    };
    Some(if in_points && value > 0 {
        LineSpacing::Points(f32::from(value))
    } else {
        LineSpacing::Proportional(1.0 + f32::from(value) * 0.5)
    })
}

fn tab_stop(r: &ByteReader, at: usize, generation: Generation) -> Option<TabStop> {
    let flags = r.u8_at(at + 2)?;
    let (align, leader) = match generation {
        Generation::ClarisWorks1 => (flags & 3, 0),
        Generation::AppleWorks6 => ((flags >> 5) & 3, flags & 3),
        _ => (flags >> 6, flags & 3),
    };
    Some(TabStop {
        position: f32::from(i16_at(r, at)?),
        alignment: match align {
            0 => TabAlignment::Left,
            1 => TabAlignment::Center,
            2 => TabAlignment::Right,
            _ => TabAlignment::Decimal,
        },
        leader: [None, Some(b'.'), Some(b'-'), Some(b'_')][usize::from(leader)],
        decimal_char: r.u8_at(at + 3)?,
    })
}

fn i16_at(r: &ByteReader, at: usize) -> Option<i16> {
    r.u16_at(at).map(|v| i16::from_be_bytes(v.to_be_bytes()))
}

#[cfg(test)]
#[path = "ruler_test.rs"]
mod tests;
