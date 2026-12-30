//! Tests of the chart block decoder on synthetic blocks laid out as the corpus charts are
//! (`docs/format/charts.md`).

use super::parts::{AXIS_FLAGS, AXIS_MAX, AXIS_MIN, AXIS_STEP, AXIS_TITLE, RECORD_STYLE, RECORD_TEXT};
use super::*;

/// A block with `records` series records (the last one is the legend's).
fn block(records: u16) -> Vec<u8> {
    let mut body = vec![0u8; LIST_HEAD + HEADER_SIZE + RECORD_SIZE * usize::from(records)];
    body[0..2].copy_from_slice(&records.to_be_bytes());
    body[2..4].copy_from_slice(&[0xff, 0xff]);
    body[4..8].copy_from_slice(&206u32.to_be_bytes());
    body[8..10].copy_from_slice(&836u16.to_be_bytes());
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

/// Writes an 80-bit extended number (exponent, top mantissa word) at `at`.
fn put_extended(body: &mut [u8], at: usize, exponent: u16, mantissa: u16) {
    body[at..at + 2].copy_from_slice(&exponent.to_be_bytes());
    body[at + 2..at + 4].copy_from_slice(&mantissa.to_be_bytes());
}

#[test]
fn decodes_the_cells_gallery_boxes_and_title() {
    let chart = parse_chart(&block(2), Some(b"\x05Gross"), Generation::ClarisWorks5).unwrap();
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
fn rejects_blocks_whose_list_head_does_not_match_their_size() {
    let mut body = block(2);
    body.push(0);
    assert_eq!(parse_chart(&body, None, Generation::ClarisWorks5), None);
    let mut body = block(2);
    body[1] = 3;
    assert_eq!(parse_chart(&body, None, Generation::ClarisWorks5), None);
    let bad_title = parse_chart(&block(2), Some(b"\x09Gross"), Generation::ClarisWorks5).unwrap();
    assert_eq!(bad_title.title, Vec::<u8>::new());
}

#[test]
fn decodes_the_flags() {
    let mut body = block(2);
    body[FLAGS] = 0x44;
    body[FLAGS + 1] = 0x54;
    body[BOX_SHADOW] = 0x80;
    let chart = parse_chart(&body, None, Generation::ClarisWorks5).unwrap();
    assert!(
        chart.series_in_rows && chart.legend_shown && chart.three_d && chart.bar_shadow && chart.box_shadow
    );
    assert!(chart.first_row_labels);
    let chart = parse_chart(&block(2), None, Generation::ClarisWorks5).unwrap();
    assert!(
        !(chart.series_in_rows
            || chart.legend_shown
            || chart.three_d
            || chart.bar_shadow
            || chart.box_shadow)
    );
}

#[test]
fn decodes_the_value_axis_scale_and_title() {
    let mut body = block(2);
    // 120000 = 1.831… × 2^16 (Event Budget), step 25 = 1.5625 × 2^4 (Olympic Project).
    put_extended(&mut body, Y_AXIS + AXIS_MAX, 0x400f, 0xea60);
    put_extended(&mut body, Y_AXIS + AXIS_MIN, 0xbffb, 0xcccc);
    put_extended(&mut body, Y_AXIS + AXIS_STEP, 0x4003, 0xc800);
    body[Y_AXIS + AXIS_FLAGS + 1] = 0x62;
    body[Y_AXIS + AXIS_TITLE..Y_AXIS + AXIS_TITLE + 7].copy_from_slice(b"\x06AMOUNT");
    let chart = parse_chart(&body, None, Generation::ClarisWorks5).unwrap();
    let axis = &chart.y_axis;
    assert_eq!((axis.max, axis.step, axis.flags), (120_000.0, 25.0, 0x62));
    assert!((axis.min + 0.1).abs() < 1e-3);
    assert_eq!(axis.title, b"AMOUNT");
    assert_eq!(chart.x_axis.max, 0.0);
}

#[test]
fn a_chart_without_area_is_not_a_chart() {
    let mut flat = block(1);
    flat[SIZE + 4..SIZE + 6].copy_from_slice(&0i16.to_be_bytes());
    assert!(parse_chart(&flat, None, Generation::ClarisWorks5).is_none());
    let mut placed = block(1);
    placed[SIZE + 3] = 1; // the word before the size is not zero
    assert!(parse_chart(&placed, None, Generation::ClarisWorks5).is_none());
    assert!(parse_chart(&block(1), None, Generation::ClarisWorks5).is_some());
}

#[test]
fn decodes_series_and_legend_styles() {
    let mut body = block(3);
    let first = LIST_HEAD + HEADER_SIZE;
    body[first..first + 3].copy_from_slice(&[6, 2, 0x2a]);
    // Text: 9 points in colour 9 (blue), style lookup id 48.
    body[first + RECORD_TEXT..first + RECORD_TEXT + 2].copy_from_slice(&[9, 9]);
    body[first + RECORD_TEXT + 6..first + RECORD_TEXT + 8].copy_from_slice(&48i16.to_be_bytes());
    // Line 1 point, line colour 9, fill 9, line pattern 2, fill pattern 20 (stripes).
    body[first + RECORD_STYLE..first + RECORD_STYLE + 8].copy_from_slice(&[1, 0, 9, 9, 0, 2, 0, 20]);
    let legend = first + 2 * RECORD_SIZE;
    body[legend + RECORD_STYLE..legend + RECORD_STYLE + 8].copy_from_slice(&[1, 0, 3, 15, 0, 2, 0, 2]);
    let chart = parse_chart(&body, None, Generation::ClarisWorks5).unwrap();
    assert_eq!(chart.series.len(), 2);
    let series = &chart.series[0];
    assert_eq!((series.marker_size, series.marker), (6, 2));
    assert_eq!(
        (series.text.size, series.text.color_index, series.text.style_id),
        (9, 9, 48)
    );
    let style = &series.style;
    assert_eq!(
        (style.line_width, style.fill_color_index, style.fill_pattern),
        (1.0, 9, 20)
    );
    let legend = chart.legend.unwrap();
    assert_eq!(
        (legend.style.line_color_index, legend.style.fill_color_index),
        (3, 15)
    );
}
