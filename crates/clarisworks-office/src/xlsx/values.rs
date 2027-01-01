//! One cell value into a worksheet: numbers (dates moved from ClarisWorks' 1904 day count to
//! Excel's 1900 one), text, logical values, errors (as the error literal, e.g. `=#DIV/0!`),
//! and formulas translated to Excel with the saved result, else the saved result alone.

use super::formulas::{Translator, Untranslated};
use super::XlsxReport;
use clarisworks::{CellValue, Encoding};
use rust_xlsxwriter::{Format, Formula, Worksheet, XlsxError};

/// Days from Excel's day 0 (1899-12-31, with its 1900 leap day) to 1904-01-01.
pub const DAYS_1900_TO_1904: f64 = 1462.0;
/// Longest text Excel keeps in a cell.
const MAX_TEXT: usize = 32_767;

/// Where and how one value is written.
pub struct Target<'a> {
    /// The worksheet.
    pub sheet: &'a mut Worksheet,
    /// 0-based row.
    pub row: u32,
    /// 0-based column.
    pub column: u16,
    /// The cell's format.
    pub format: &'a Format,
    /// Numbers are dates (shifted to Excel's days).
    pub date: bool,
}

/// Writes `value`, counting formulas in `report`.
///
/// # Errors
///
/// The XLSX writer's error for a cell outside Excel's grid.
pub fn write_value(
    target: &mut Target,
    value: &CellValue,
    translator: &Translator,
    report: &mut XlsxReport,
) -> Result<(), XlsxError> {
    let (row, column, format) = (target.row, target.column, target.format);
    match value {
        CellValue::Number { value, .. } => {
            target
                .sheet
                .write_number_with_format(row, column, shifted(*value, target.date), format)?;
        }
        CellValue::Text(bytes) => {
            let text = text(bytes, translator.encoding);
            target.sheet.write_string_with_format(row, column, text, format)?;
        }
        CellValue::Boolean(value) => {
            target
                .sheet
                .write_boolean_with_format(row, column, *value, format)?;
        }
        CellValue::Error(code) => {
            let error = error_text(*code);
            let formula = Formula::new(format!("={error}")).set_result(error);
            target
                .sheet
                .write_formula_with_format(row, column, formula, format)?;
        }
        CellValue::Formula { expr, cached, .. } => {
            report.formulas += 1;
            match translator.formula(expr.as_ref()) {
                Ok(text) => {
                    report.formulas_translated += 1;
                    let result = cached
                        .as_deref()
                        .map_or_else(String::new, |c| result_text(c, target.date, translator.encoding));
                    target.sheet.write_formula_with_format(
                        row,
                        column,
                        Formula::new(text).set_result(result),
                        format,
                    )?;
                }
                Err(reason) => {
                    *report.untranslated.entry(reason_text(&reason)).or_insert(0) += 1;
                    if let Some(cached) = cached
                        .as_deref()
                        .filter(|c| !matches!(c, CellValue::Formula { .. }))
                    {
                        write_value(target, cached, translator, report)?;
                    } else {
                        target.sheet.write_blank(row, column, format)?;
                    }
                }
            }
        }
        CellValue::Blank | CellValue::Unknown { .. } => {
            target.sheet.write_blank(row, column, format)?;
        }
    }
    Ok(())
}

/// A number, moved to Excel's day count when it is a date.
#[must_use]
pub fn shifted(value: f64, date: bool) -> f64 {
    if date {
        value + DAYS_1900_TO_1904
    } else {
        value
    }
}

fn text(bytes: &[u8], encoding: Encoding) -> String {
    let decoded = encoding.decode(bytes);
    decoded.chars().take(MAX_TEXT).collect()
}

fn result_text(value: &CellValue, date: bool, encoding: Encoding) -> String {
    match value.shown() {
        CellValue::Number { value, .. } => format!("{}", shifted(*value, date)),
        CellValue::Text(bytes) => text(bytes, encoding),
        CellValue::Boolean(true) => "TRUE".into(),
        CellValue::Boolean(false) => "FALSE".into(),
        CellValue::Error(code) => error_text(*code).into(),
        _ => String::new(),
    }
}

/// Excel's error literal for a ClarisWorks error code (2 is a division by zero; AppleWorks'
/// `#ERROR!` has no Excel twin, so `#VALUE!` stands in).
#[must_use]
pub fn error_text(code: u8) -> &'static str {
    if code == 2 {
        "#DIV/0!"
    } else {
        "#VALUE!"
    }
}

fn reason_text(reason: &Untranslated) -> String {
    match reason {
        Untranslated::Undecoded => "undecoded tokens".into(),
        Untranslated::Function(name) => format!("function {name}"),
        Untranslated::Field => "field reference".into(),
    }
}
