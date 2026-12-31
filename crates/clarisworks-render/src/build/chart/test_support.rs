//! Synthetic charts and sheets for the chart renderer's unit tests.

use clarisworks::{
    Cell, CellFormat, CellValue, Chart, ChartAxis, ChartSeries, ChartText, FillKind, GraphicStyle, Rect,
    Spreadsheet, Wrap,
};

/// A cell value for [`sheet`]: text or a number.
pub enum V {
    T(&'static str),
    N(f64),
    E,
}

/// A sheet (zone 1) whose rows start at A1.
pub fn sheet(rows: &[&[V]]) -> Spreadsheet {
    let mut cells = Vec::new();
    for (r, row) in rows.iter().enumerate() {
        for (c, v) in row.iter().enumerate() {
            let value = match v {
                V::T(text) => CellValue::Text(text.as_bytes().to_vec()),
                V::N(value) => CellValue::Number {
                    value: *value,
                    raw: Vec::new(),
                },
                V::E => continue,
            };
            cells.push(Cell {
                row: u32::try_from(r).unwrap(),
                column: u32::try_from(c).unwrap(),
                value,
                offset: 0,
                style: None,
                format: CellFormat::default(),
                font: None,
            });
        }
    }
    Spreadsheet {
        offset: 0,
        zone_id: 1,
        max_column: 255,
        max_row: 255,
        cells,
        column_widths: Vec::new(),
        row_heights: Vec::new(),
        print: None,
        row_breaks: Vec::new(),
    }
}

/// A solid style with line colour `line` and fill colour `fill` (palette indexes).
pub fn style(line: u8, fill: u8) -> GraphicStyle {
    let palette = |i| clarisworks::palette_color(clarisworks::Generation::ClarisWorks5, i);
    GraphicStyle {
        line_width: 1.0,
        line_color_index: line,
        fill_color_index: fill,
        line_color: palette(line),
        fill_color: palette(fill),
        line_pattern: 2,
        fill_pattern: 2,
        fill_kind: FillKind::Pattern,
        wrap: Wrap::None,
        wrap_gutter: None,
        arrows: (false, false),
    }
}

/// A 9-point black text style without a font.
pub fn text() -> ChartText {
    ChartText {
        size: 9,
        color_index: 1,
        color: None,
        style_id: -1,
        font: None,
    }
}

fn axis(max: f64, step: f64) -> ChartAxis {
    ChartAxis {
        max,
        min: 0.0,
        step,
        flags: 0x68,
        text: text(),
        style: style(1, 0),
        title: Vec::new(),
    }
}

/// A 360 × 224 chart of `range` (top, left, bottom, right) with a plot area at
/// (40, 50)–(300, 190), a legend box and three series records.
pub fn chart(gallery: i16, range: [u16; 4], in_rows: bool) -> Chart {
    let record = |fill| ChartSeries {
        marker_size: 6,
        marker: 2,
        text: text(),
        style: style(1, fill),
    };
    let rect = |left, top, right, bottom| Rect {
        left,
        top,
        right,
        bottom,
    };
    Chart {
        sheet_zone: 1,
        range,
        gallery,
        series_in_rows: in_rows,
        legend_shown: true,
        three_d: false,
        bar_shadow: false,
        box_shadow: false,
        first_row_labels: false,
        title_box: Some(rect(100.0, 10.0, 260.0, 28.0)),
        title_text: text(),
        title_style: style(1, 0),
        legend_box: Some(rect(310.0, 40.0, 355.0, 90.0)),
        plot_box: Some(rect(50.0, 40.0, 300.0, 190.0)),
        x_axis: axis(0.0, 0.0),
        y_axis: axis(100.0, 0.0),
        series: vec![record(6), record(9), record(4)],
        legend: Some(record(0)),
        title: b"Title".to_vec(),
    }
}
