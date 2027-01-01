//! Spreadsheets and databases as worksheets.

use super::formats::{cell_format, is_date, CellLook};
use super::formulas::Translator;
use super::values::{write_value, Target};
use super::XlsxReport;
use clarisworks::{
    CellFormat, CellValue, Database, DateFormat, Document, Encoding, FieldKind, NumberFormat, Spreadsheet,
    TimeFormat,
};
use rust_xlsxwriter::{Worksheet, XlsxError};

/// Excel's last column (0-based).
const LAST_COLUMN: u32 = 16_383;
/// Excel's last row (0-based).
const LAST_ROW: u32 = 1_048_575;
/// Seconds in a day (database times are seconds since midnight).
const DAY_SECONDS: f64 = 86_400.0;

/// Writes `sheet`: column widths, row heights, then every stored cell with its format.
///
/// # Errors
///
/// The XLSX writer's error.
pub fn write_spreadsheet(
    worksheet: &mut Worksheet,
    doc: &Document,
    sheet: &Spreadsheet,
    encoding: Encoding,
    report: &mut XlsxReport,
) -> Result<(), XlsxError> {
    let used = sheet
        .cells
        .iter()
        .map(|c| c.column)
        .max()
        .unwrap_or(0)
        .min(LAST_COLUMN);
    for column in 0..=used {
        let points = f64::from(sheet.column_width(column));
        worksheet.set_column_width_pixels(narrow(column), pixels(points))?;
    }
    for &(row, height) in sheet.row_heights.iter().filter(|(row, _)| *row <= LAST_ROW) {
        worksheet.set_row_height(row, f64::from(height))?;
    }
    let translator = Translator { encoding, row: None };
    for cell in sheet
        .cells
        .iter()
        .filter(|c| c.row <= LAST_ROW && c.column <= LAST_COLUMN)
    {
        let look = CellLook {
            format: cell.format,
            font: cell.font.as_ref(),
            fill: cell.style.and_then(|style| doc.cell_fill(style)),
            bold: false,
        };
        let format = cell_format(doc, encoding, &look);
        let mut target = Target {
            sheet: worksheet,
            row: cell.row,
            column: narrow(cell.column),
            format: &format,
            date: is_date(&cell.format),
        };
        write_value(&mut target, &cell.value, &translator, report)?;
        report.cells += 1;
    }
    Ok(())
}

/// Writes `database`: the field names in bold on row 1, then one row per record; dates and
/// times become Excel dates and times, calculations their formula over the record's row.
///
/// # Errors
///
/// The XLSX writer's error.
pub fn write_database(
    worksheet: &mut Worksheet,
    doc: &Document,
    database: &Database,
    encoding: Encoding,
    report: &mut XlsxReport,
) -> Result<(), XlsxError> {
    let header = cell_format(
        doc,
        encoding,
        &CellLook {
            bold: true,
            ..CellLook::default()
        },
    );
    let mut widths: Vec<usize> = Vec::new();
    for (index, field) in database.fields.iter().enumerate().take(LAST_COLUMN as usize + 1) {
        let name = encoding.decode(&field.name);
        widths.push(name.chars().count());
        worksheet.write_string_with_format(0, column_of(index), name, &header)?;
    }
    for (number, record) in database.records.iter().enumerate().take(LAST_ROW as usize) {
        let row = u32::try_from(number + 1).unwrap_or(LAST_ROW);
        let translator = Translator {
            encoding,
            row: Some(row),
        };
        for (index, value) in record.iter().enumerate().take(LAST_COLUMN as usize + 1) {
            let field = database.fields.get(index);
            let (format, value) = field_value(field.map(|f| f.kind), value);
            let value = match (field, &value) {
                (Some(field), CellValue::Number { .. } | CellValue::Text(_) | CellValue::Boolean(_))
                    if field.kind.is_computed() && field.formula.is_some() =>
                {
                    CellValue::Formula {
                        tokens: Vec::new(),
                        expr: field.formula.clone(),
                        text: None,
                        cached: Some(Box::new(value.clone())),
                    }
                }
                _ => value,
            };
            let look = CellLook {
                format,
                ..CellLook::default()
            };
            let excel = cell_format(doc, encoding, &look);
            let column = column_of(index);
            let mut target = Target {
                sheet: worksheet,
                row,
                column,
                format: &excel,
                date: false,
            };
            write_value(&mut target, &value, &translator, report)?;
            report.cells += 1;
            if let Some(width) = widths.get_mut(index) {
                *width = (*width).max(shown_length(&value));
            }
        }
    }
    for (index, width) in widths.iter().enumerate() {
        let chars = (*width).clamp(6, 50);
        // At most 50 characters: exact in f64.
        #[allow(clippy::cast_precision_loss)]
        worksheet.set_column_width(column_of(index), chars as f64 + 1.0)?;
    }
    Ok(())
}

/// The format and value of a record value: dates as Excel days, times as fractions of a day.
fn field_value(kind: Option<FieldKind>, value: &CellValue) -> (CellFormat, CellValue) {
    let number = |value: f64, format: NumberFormat| {
        let cell = CellFormat {
            number: format,
            ..CellFormat::default()
        };
        (
            cell,
            CellValue::Number {
                value,
                raw: Vec::new(),
            },
        )
    };
    match (kind, value) {
        (Some(FieldKind::Date), CellValue::Number { value, .. }) => number(
            value + super::values::DAYS_1900_TO_1904,
            NumberFormat::Date(DateFormat::Numeric),
        ),
        (Some(FieldKind::Time), CellValue::Number { value, .. }) => number(
            value / DAY_SECONDS,
            NumberFormat::Time(TimeFormat::HourMinuteSecond12),
        ),
        _ => (CellFormat::default(), value.clone()),
    }
}

fn shown_length(value: &CellValue) -> usize {
    match value.shown() {
        CellValue::Text(bytes) => bytes.len(),
        CellValue::Number { .. } => 10,
        _ => 0,
    }
}

fn pixels(points: f64) -> u32 {
    // Column widths are a few hundred points at most; clamp keeps the cast exact.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let px = (points * 96.0 / 72.0).round().clamp(0.0, 4000.0) as u32;
    px
}

fn column_of(index: usize) -> u16 {
    u16::try_from(index.min(LAST_COLUMN as usize)).unwrap_or(u16::MAX)
}

fn narrow(column: u32) -> u16 {
    u16::try_from(column.min(LAST_COLUMN)).unwrap_or(u16::MAX)
}
