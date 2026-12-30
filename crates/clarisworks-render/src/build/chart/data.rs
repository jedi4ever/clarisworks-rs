//! The numbers and labels a chart takes from its cells (`docs/format/charts.md`, "Series").
//!
//! Each column of the range is a series, or each row when the chart says so. The range's
//! first line along the series (its first row for column series) names the series when it
//! holds text, or when the chart says its numbers are labels (`Annual Report`'s years); the
//! first line across them labels the categories under the same rule. Values are the cells'
//! numbers or saved formula results; other cells count as missing. X-Y scatter charts pair
//! the data lines: x values, then y values, named after the x line (`Lab Report`).

use clarisworks::{Cell, CellFormat, CellValue, Chart, Encoding, Spreadsheet};

/// Most cells a chart reads (the corpus's largest range has 50).
const MAX_CELLS: usize = 10_000;

/// One series: its name and a value per category (x values too in a scatter chart).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Series {
    /// The name the legend shows (empty when the range has no name line).
    pub name: String,
    /// One value per category; `None` for a cell without a number.
    pub values: Vec<Option<f64>>,
    /// X values of a scatter chart's points (empty otherwise).
    pub x: Vec<Option<f64>>,
}

/// The series, category labels and number formats of a chart's range.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ChartData {
    /// One label per category (empty strings without a label line).
    pub categories: Vec<String>,
    /// The series in order.
    pub series: Vec<Series>,
    /// Format of the first value cell: the value axis labels use it.
    pub value_format: Option<CellFormat>,
    /// Format of the first x value cell (scatter charts).
    pub x_format: Option<CellFormat>,
    /// The text of the range's top-left cell when both its first row and column label the
    /// chart (`Newsletter 2` prints it as the title it does not store).
    pub corner: String,
}

/// The data of `chart` read from `sheet`; `None` when the range is empty or too large.
#[must_use]
pub fn chart_data(
    chart: &Chart,
    sheet: &Spreadsheet,
    encoding: Encoding,
    scatter: bool,
) -> Option<ChartData> {
    let [top, left, bottom, right] = chart.range.map(u32::from);
    let (rows, columns) = (bottom.checked_sub(top)? + 1, right.checked_sub(left)? + 1);
    let size = usize::try_from(rows)
        .ok()?
        .checked_mul(usize::try_from(columns).ok()?)?;
    if size > MAX_CELLS {
        return None;
    }
    // (category, series) → cell, whatever the orientation.
    let (categories, lines) = if chart.series_in_rows {
        (columns, rows)
    } else {
        (rows, columns)
    };
    let cell = |category: u32, line: u32| {
        if chart.series_in_rows {
            sheet.cell(top + line, left + category)
        } else {
            sheet.cell(top + category, left + line)
        }
    };
    let names_forced = chart.first_row_labels && !chart.series_in_rows;
    let labels_forced = chart.first_row_labels && chart.series_in_rows;
    let first_line = u32::from(lines > 1);
    let first_category = u32::from(categories > 1);
    let named = categories > 1 && (names_forced || (first_line..lines).any(|l| is_label(cell(0, l))));
    let labelled = lines > 1 && (labels_forced || (first_category..categories).any(|c| is_label(cell(c, 0))));
    let (from_category, from_line) = (u32::from(named), u32::from(labelled));
    let shown = |c: Option<&Cell>| c.map(|c| c.shown_text(encoding)).unwrap_or_default();
    let value_line = |line: u32| -> Vec<Option<f64>> {
        (from_category..categories)
            .map(|c| cell(c, line).and_then(|c| c.value.number()))
            .collect()
    };
    let name = |line: u32| {
        if named {
            shown(cell(0, line))
        } else {
            String::new()
        }
    };
    let data_lines: Vec<u32> = (from_line..lines).collect();
    let series: Vec<Series> = if scatter {
        data_lines
            .chunks(2)
            .filter(|pair| pair.len() == 2)
            .map(|pair| Series {
                name: name(pair[0]),
                values: value_line(pair[1]),
                x: value_line(pair[0]),
            })
            .collect()
    } else {
        data_lines
            .iter()
            .map(|&line| Series {
                name: name(line),
                values: value_line(line),
                x: Vec::new(),
            })
            .collect()
    };
    let format_of = |lines: &mut dyn Iterator<Item = u32>| {
        lines
            .flat_map(|l| (from_category..categories).map(move |c| (c, l)))
            .find_map(|(c, l)| {
                cell(c, l)
                    .filter(|c| c.value.number().is_some())
                    .map(|c| c.format)
            })
    };
    let step = if scatter { 2 } else { 1 };
    let value_lines = data_lines
        .iter()
        .copied()
        .skip(usize::from(scatter))
        .step_by(step);
    Some(ChartData {
        categories: (from_category..categories)
            .map(|c| {
                if labelled {
                    shown(cell(c, 0))
                } else {
                    String::new()
                }
            })
            .collect(),
        value_format: format_of(&mut value_lines.into_iter()),
        x_format: format_of(&mut data_lines.iter().copied().step_by(2)).filter(|_| scatter),
        corner: if named && labelled {
            shown(cell(0, 0))
        } else {
            String::new()
        },
        series,
    })
}

/// A cell that labels rather than holds a value: text, or a formula whose result is text.
fn is_label(cell: Option<&Cell>) -> bool {
    matches!(cell.map(|c| c.value.shown()), Some(CellValue::Text(text)) if !text.is_empty())
}

#[cfg(test)]
#[path = "data_test.rs"]
mod tests;
