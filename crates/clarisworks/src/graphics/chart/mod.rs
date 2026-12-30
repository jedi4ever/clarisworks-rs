//! What the parser decodes of a chart object's two data blocks (generations 4–5): the cells
//! it charts and how, its gallery code and flags, the boxes and styles of its title, legend
//! and plot area, its two axes, the series styles and its title. Layout and sources:
//! `docs/format/charts.md` (corpus experiments against AppleWorks 6's prints and libmwaw's
//! debug listing of the block's list head; libmwaw skips charts).

mod fonts;
mod parts;

use crate::byte_reader::ByteReader;
use crate::graphics::geometry::Rect;
use crate::graphics::style::GraphicStyle;
use crate::Generation;
pub(crate) use fonts::resolve_chart_fonts;
use parts::{chart_axis, chart_series, chart_style, chart_text};
pub use parts::{ChartAxis, ChartSeries, ChartText};
use serde::Serialize;

/// The block is a list: record count, -1, record size, header size, 1; then the header and
/// the records.
const LIST_HEAD: usize = 12;
const HEADER_SIZE: usize = 836;
const RECORD_SIZE: usize = 206;
/// Field offsets in the block body (list head included).
const SHEET_ZONE: usize = 16;
const RANGE: usize = 20;
const GALLERY: usize = 34;
const FLAGS: usize = 36;
const TITLE_TEXT: usize = 68;
const TITLE_STYLE: usize = 100;
const TITLE_BOX: usize = 226;
const X_AXIS: usize = 236;
const Y_AXIS: usize = 522;
const LEGEND_BOX: usize = 810;
const BOX_SHADOW: usize = 820;
const SIZE: usize = 832;
const PLOT_BOX: usize = 840;

/// A chart's decoded fields. Boxes are in points from the chart's top-left corner.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[allow(clippy::struct_excessive_bools)] // one flag byte pair, each bit its own setting
pub struct Chart {
    /// The spreadsheet zone whose cells it charts (1 = the document's own sheet).
    pub sheet_zone: u32,
    /// The charted cells: top row, left column, bottom row, right column (0-based).
    pub range: [u16; 4],
    /// The gallery code: 0 bar, 1 stacked bar, 2 pictogram, 4 line, 8 pie, 11 X-Y scatter in
    /// the corpus; other values are not confirmed.
    pub gallery: i16,
    /// Each row of the range is a series (otherwise each column).
    pub series_in_rows: bool,
    /// The legend is drawn.
    pub legend_shown: bool,
    /// Bars have depth and pies are tilted.
    pub three_d: bool,
    /// Bars cast a shadow (`Annual Report`, `Lease vs Purchase`).
    pub bar_shadow: bool,
    /// The title and legend boxes cast a shadow (`Memo 1`, `Mortgage Analyzer`).
    pub box_shadow: bool,
    /// The range's first row labels the chart even though it holds numbers.
    pub first_row_labels: bool,
    /// The title's box; `None` when the chart has no title box.
    pub title_box: Option<Rect>,
    /// The title's text style.
    pub title_text: ChartText,
    /// The title box's line and fill.
    pub title_style: GraphicStyle,
    /// The legend's box (stored even when the legend is hidden).
    pub legend_box: Option<Rect>,
    /// The plot area.
    pub plot_box: Option<Rect>,
    /// The category axis (the X axis of a scatter chart).
    pub x_axis: ChartAxis,
    /// The value axis.
    pub y_axis: ChartAxis,
    /// One record per series, in series order (there may be more than series).
    pub series: Vec<ChartSeries>,
    /// The legend's text and box style (the block's last record).
    pub legend: Option<ChartSeries>,
    /// The title, in the document's encoding (empty: none).
    pub title: Vec<u8>,
}

/// Decodes the first data block (`body`) and the title block; `None` when the first block's
/// list head, size or chart size does not validate.
#[must_use]
pub fn parse_chart(body: &[u8], title: Option<&[u8]>, generation: Generation) -> Option<Chart> {
    let reader = ByteReader::new(body);
    let count = usize::from(reader.u16_at(0)?);
    let sized = reader.u32_at(4)? == 206 && usize::from(reader.u16_at(8)?) == HEADER_SIZE;
    if !sized || body.len() != LIST_HEAD + HEADER_SIZE + RECORD_SIZE * count {
        return None;
    }
    let (height, width) = (reader.i16_at(SIZE + 4)?, reader.i16_at(SIZE + 6)?);
    if reader.i32_at(SIZE)? != 0 || height <= 0 || width <= 0 {
        return None;
    }
    let field = |at: usize| reader.u16_at(at);
    let range = [
        field(RANGE)?,
        field(RANGE + 2)?,
        field(RANGE + 4)?,
        field(RANGE + 6)?,
    ];
    let inside = |at: usize| boxed(&reader, at, height, width);
    let (flags, more) = (reader.u8_at(FLAGS)?, reader.u8_at(FLAGS + 1)?);
    let mut records: Vec<ChartSeries> = (0..count)
        .map(|i| chart_series(&reader, LIST_HEAD + HEADER_SIZE + RECORD_SIZE * i, generation))
        .collect::<Option<_>>()?;
    let legend = records.pop();
    Some(Chart {
        sheet_zone: reader.u32_at(SHEET_ZONE)?,
        range,
        gallery: reader.i16_at(GALLERY)?,
        series_in_rows: flags & 0x04 != 0,
        legend_shown: flags & 0x40 != 0,
        three_d: more & 0x40 != 0,
        bar_shadow: more & 0x04 != 0,
        box_shadow: reader.u16_at(BOX_SHADOW)? & 0x8000 != 0,
        first_row_labels: more & 0x10 != 0,
        title_box: inside(TITLE_BOX),
        title_text: chart_text(&reader, TITLE_TEXT, generation)?,
        title_style: chart_style(&reader, TITLE_STYLE, generation)?,
        legend_box: inside(LEGEND_BOX),
        plot_box: inside(PLOT_BOX),
        x_axis: chart_axis(&reader, X_AXIS, generation)?,
        y_axis: chart_axis(&reader, Y_AXIS, generation)?,
        series: records,
        legend,
        title: title
            .and_then(|block| {
                let (&length, text) = block.split_first()?;
                (usize::from(length) == text.len()).then(|| text.to_vec())
            })
            .unwrap_or_default(),
    })
}

/// The box stored at `at` (top, left, bottom, right) when it is a non-empty box inside the
/// chart.
fn boxed(reader: &ByteReader, at: usize, height: i16, width: i16) -> Option<Rect> {
    let [top, left, bottom, right] = [
        reader.i16_at(at)?,
        reader.i16_at(at + 2)?,
        reader.i16_at(at + 4)?,
        reader.i16_at(at + 6)?,
    ];
    let valid = 0 <= top && top < bottom && bottom <= height && 0 <= left && left < right && right <= width;
    valid.then(|| Rect {
        left: f32::from(left),
        top: f32::from(top),
        right: f32::from(right),
        bottom: f32::from(bottom),
    })
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
