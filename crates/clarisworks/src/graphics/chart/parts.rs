//! The parts of a chart block that share one shape: a text style, a line and fill style,
//! the two axes and the per-series records (`docs/format/charts.md`).

use crate::byte_reader::ByteReader;
use crate::graphics::style::{GraphicStyle, StyleBytes};
use crate::table::extended::extended_to_f64;
use crate::{palette_color, CharRun, Generation, Rgb};
use serde::Serialize;

/// Offsets inside an axis part (from its start: 236 for the category axis, 522 for the
/// value axis): four 80-bit numbers, the flag word, the text and line style, the title.
pub(super) const AXIS_MAX: usize = 2;
pub(super) const AXIS_MIN: usize = 12;
pub(super) const AXIS_STEP: usize = 32;
pub(super) const AXIS_FLAGS: usize = 52;
const AXIS_TEXT: usize = 88;
const AXIS_STYLE: usize = 120;
pub(super) const AXIS_TITLE: usize = 248;
/// Longest axis title: the field ends where the next part starts.
const AXIS_TITLE_ROOM: usize = 37;
/// Offsets inside a 206-byte series record.
pub(super) const RECORD_TEXT: usize = 32;
pub(super) const RECORD_STYLE: usize = 64;

/// How a chart part's text is drawn.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ChartText {
    /// Size in points.
    pub size: u8,
    /// Palette index of the text colour.
    pub color_index: u8,
    /// The text colour, `None` outside the palette.
    pub color: Option<Rgb>,
    /// Style lookup id whose character style gives the font.
    pub style_id: i16,
    /// The character style `style_id` leads to (font, face), when it resolves.
    pub font: Option<CharRun>,
}

/// One axis: its scale (stored as AppleWorks last drew it), flags, text and line style.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ChartAxis {
    /// Largest value on the axis (0 with `min`: not stored, e.g. a category axis).
    pub max: f64,
    /// Smallest value on the axis.
    pub min: f64,
    /// Distance between labelled values; 0 lets AppleWorks choose it.
    pub step: f64,
    /// Flag word: 0x02 shows the axis title, 0x08 picks the step automatically (clear on
    /// the axes whose scale was typed in).
    pub flags: u16,
    /// The labels' text style.
    pub text: ChartText,
    /// The axis's line style: its line pattern draws the grid lines.
    pub style: GraphicStyle,
    /// The axis title (empty: none), in the document's encoding.
    pub title: Vec<u8>,
}

/// A series record: its marker, label text and line and fill style. The last record of a
/// chart holds the legend's text and box style instead.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ChartSeries {
    /// Marker size in points (line and scatter charts).
    pub marker_size: u8,
    /// Marker shape: 1 a cross (`Lab Report`), 2 a dot (`Function Lesson`).
    pub marker: u8,
    /// Text style of the series' labels (and the legend's, in the legend record).
    pub text: ChartText,
    /// Line and fill of the series' bars, wedges, lines and markers.
    pub style: GraphicStyle,
}

/// The text style whose size byte is at `at`.
pub(super) fn chart_text(reader: &ByteReader, at: usize, generation: Generation) -> Option<ChartText> {
    let color_index = reader.u8_at(at + 1)?;
    Some(ChartText {
        size: reader.u8_at(at)?,
        color_index,
        color: palette_color(generation, color_index),
        style_id: reader.i16_at(at + 6)?,
        font: None,
    })
}

/// The line and fill style stored at `at` as in an object record: line width (8.8
/// fixed point), line colour, fill colour, line pattern, fill pattern (16 bits each).
pub(super) fn chart_style(reader: &ByteReader, at: usize, generation: Generation) -> Option<GraphicStyle> {
    let raw = StyleBytes {
        flags: 0,
        zone_type: 0,
        line_width: reader.i16_at(at)?,
        line_color: reader.u8_at(at + 2)?,
        fill_color: reader.u8_at(at + 3)?,
        line_pattern: reader.u8_at(at + 5)?,
        fill_pattern: reader.u8_at(at + 7)?,
    };
    Some(GraphicStyle::from_bytes(&raw, generation))
}

/// The axis part starting at `at`.
pub(super) fn chart_axis(reader: &ByteReader, at: usize, generation: Generation) -> Option<ChartAxis> {
    let number = |offset: usize| {
        reader
            .slice(at + offset, 10)
            .map(|b| extended_to_f64(b).unwrap_or(0.0))
    };
    Some(ChartAxis {
        max: number(AXIS_MAX)?,
        min: number(AXIS_MIN)?,
        step: number(AXIS_STEP)?,
        flags: reader.u16_at(at + AXIS_FLAGS)?,
        text: chart_text(reader, at + AXIS_TEXT, generation)?,
        style: chart_style(reader, at + AXIS_STYLE, generation)?,
        title: pascal(reader, at + AXIS_TITLE, AXIS_TITLE_ROOM).unwrap_or_default(),
    })
}

/// The series record starting at `at`.
pub(super) fn chart_series(reader: &ByteReader, at: usize, generation: Generation) -> Option<ChartSeries> {
    Some(ChartSeries {
        marker_size: reader.u8_at(at)?,
        marker: reader.u8_at(at + 1)?,
        text: chart_text(reader, at + RECORD_TEXT, generation)?,
        style: chart_style(reader, at + RECORD_STYLE, generation)?,
    })
}

/// A length-prefixed string of at most `room` bytes at `at`.
fn pascal(reader: &ByteReader, at: usize, room: usize) -> Option<Vec<u8>> {
    let length = usize::from(reader.u8_at(at)?);
    (length <= room).then(|| reader.slice(at + 1, length).map(<[u8]>::to_vec))?
}
