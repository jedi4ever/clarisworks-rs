//! What the parser decodes of a chart object's two data blocks (generations 4–5): the cells
//! it charts, its gallery code, the boxes of its title, legend and plot area, and its title.
//! Layout and sources: `docs/format/charts.md` (corpus experiments against AppleWorks 6's
//! prints; libmwaw skips charts).

use crate::byte_reader::ByteReader;
use crate::graphics::geometry::Rect;
use serde::Serialize;

/// Size of the first block without its series records, and of one series record.
const HEADER_SIZE: usize = 1260;
const SERIES_RECORD: usize = 206;
/// Field offsets in the first block.
const SHEET_ZONE: usize = 16;
const RANGE: usize = 20;
const GALLERY: usize = 34;
const TITLE_BOX: usize = 226;
const LEGEND_BOX: usize = 810;
const SIZE: usize = 832;
const PLOT_BOX: usize = 840;

/// A chart's decoded fields. Boxes are in points from the chart's top-left corner.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Chart {
    /// The spreadsheet zone whose cells it charts (1 = the document's own sheet).
    pub sheet_zone: u32,
    /// The charted cells: top row, left column, bottom row, right column (0-based).
    pub range: [u16; 4],
    /// The gallery code: 0 bar, 1 stacked bar, 2 pictogram, 4 line, 8 pie, 11 X-Y scatter in
    /// the corpus; other values are not confirmed.
    pub gallery: i16,
    /// The title's box; `None` when the chart has no title box.
    pub title_box: Option<Rect>,
    /// The legend's box (stored even when the legend is hidden).
    pub legend_box: Option<Rect>,
    /// The plot area.
    pub plot_box: Option<Rect>,
    /// The title, in the document's encoding (empty: none).
    pub title: Vec<u8>,
}

/// Decodes the first data block (`body`) and the title block; `None` when the first block's
/// size or chart size does not validate.
#[must_use]
pub fn parse_chart(body: &[u8], title: Option<&[u8]>) -> Option<Chart> {
    if body.len() < HEADER_SIZE || !(body.len() - HEADER_SIZE).is_multiple_of(SERIES_RECORD) {
        return None;
    }
    let reader = ByteReader::new(body);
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
    Some(Chart {
        sheet_zone: reader.u32_at(SHEET_ZONE)?,
        range,
        gallery: reader.i16_at(GALLERY)?,
        title_box: inside(TITLE_BOX),
        legend_box: inside(LEGEND_BOX),
        plot_box: inside(PLOT_BOX),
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
mod tests {
    use super::*;

    fn block() -> Vec<u8> {
        let mut body = vec![0u8; HEADER_SIZE + SERIES_RECORD];
        let mut put = |at: usize, value: i16| body[at..at + 2].copy_from_slice(&value.to_be_bytes());
        put(SHEET_ZONE + 2, 17);
        for (i, v) in [16, 1, 17, 3].into_iter().enumerate() {
            put(RANGE + 2 * i, v);
        }
        put(GALLERY, 2);
        for (i, v) in [10, 124, 31, 236].into_iter().enumerate() {
            put(TITLE_BOX + 2 * i, v);
        }
        put(SIZE + 4, 224);
        put(SIZE + 6, 360);
        for (i, v) in [52, 72, 178, 344].into_iter().enumerate() {
            put(PLOT_BOX + 2 * i, v);
        }
        body
    }

    #[test]
    fn decodes_the_cells_gallery_boxes_and_title() {
        let chart = parse_chart(&block(), Some(b"\x05Gross")).unwrap();
        assert_eq!(
            (chart.sheet_zone, chart.range, chart.gallery),
            (17, [16, 1, 17, 3], 2)
        );
        let title = chart.title_box.unwrap();
        assert_eq!(
            (title.left, title.top, title.right, title.bottom),
            (124.0, 10.0, 236.0, 31.0)
        );
        assert_eq!(chart.legend_box, None);
        assert_eq!(chart.plot_box.unwrap().right, 344.0);
        assert_eq!(chart.title, b"Gross");
    }

    #[test]
    fn rejects_blocks_of_another_size_and_bad_titles() {
        let mut body = block();
        body.push(0);
        assert_eq!(parse_chart(&body, None), None);
        let bad_title = parse_chart(&block(), Some(b"\x09Gross")).unwrap().title;
        assert_eq!(bad_title, Vec::<u8>::new());
    }
}
