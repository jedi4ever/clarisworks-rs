//! Writes cell values as CSV fields and as plain text.

use crate::table::cell_display::{libmwaw_text_number, shown_general_in, shown_number};
use crate::table::field::{DatabaseField, FieldKind};
use crate::table::number_format::{date_from_days, exact_number, general_number};
use crate::table::printed_date::printed_number;
use crate::table::value::{Cell, CellValue};
use crate::Encoding;

/// How numbers and dates are written.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Style {
    /// CSV: exact numbers, ISO dates.
    Csv,
    /// libmwaw's text output: `%g` numbers, `MM/DD/YYYY` dates.
    Text,
}

/// One CSV line: fields quoted when they hold a comma, quote or line break.
#[must_use]
pub fn csv_line(fields: &[String]) -> String {
    let mut line = fields
        .iter()
        .map(|field| {
            if field.contains([',', '"', '\n', '\r']) {
                format!("\"{}\"", field.replace('"', "\"\""))
            } else {
                field.clone()
            }
        })
        .collect::<Vec<_>>()
        .join(",");
    line.push('\n');
    line
}

/// A spreadsheet value as a CSV field: the shown value, numbers exact.
#[must_use]
pub fn csv_value(value: &CellValue, encoding: Encoding) -> String {
    write(value, encoding, Style::Csv)
}

/// A spreadsheet value as libmwaw's text output writes it.
#[must_use]
pub fn text_value(value: &CellValue, encoding: Encoding) -> String {
    write(value, encoding, Style::Text)
}

/// A spreadsheet cell as a CSV field: formatted numbers as shown, general ones exact.
#[must_use]
pub fn csv_cell(cell: &Cell, encoding: Encoding) -> String {
    formatted(cell, shown_number).unwrap_or_else(|| csv_value(&cell.value, encoding))
}

/// A spreadsheet cell as libmwaw's text output writes it (`%g` plus `$` or `%`, dates).
#[must_use]
pub fn text_cell(cell: &Cell, encoding: Encoding) -> String {
    formatted(cell, libmwaw_text_number).unwrap_or_else(|| text_value(&cell.value, encoding))
}

fn formatted(cell: &Cell, write: fn(f64, crate::table::CellFormat) -> Option<String>) -> Option<String> {
    match cell.value.shown() {
        CellValue::Number { value, .. } => write(*value, cell.format),
        _ => None,
    }
}

impl Cell {
    /// The text the cell shows and prints: its number in its format (dates as AppleWorks
    /// spells them, general numbers in full, see `shown_general_in`), text, `TRUE` / `FALSE`,
    /// `#DIV/0!` or `#ERROR!`.
    #[must_use]
    pub fn shown_text(&self, encoding: Encoding) -> String {
        formatted(self, printed_number)
            .or_else(|| formatted(self, |value, format| Some(shown_general_in(value, format))))
            .unwrap_or_else(|| text_value(&self.value, encoding))
    }
}

/// A database value as a CSV field, using the field's kind.
#[must_use]
pub fn db_csv_value(value: &CellValue, field: Option<&DatabaseField>, encoding: Encoding) -> String {
    write_field(value, field, encoding, Style::Csv)
}

/// A database value as libmwaw's text output writes it.
#[must_use]
pub fn db_text_value(value: &CellValue, field: Option<&DatabaseField>, encoding: Encoding) -> String {
    write_field(value, field, encoding, Style::Text)
}

fn write_field(value: &CellValue, field: Option<&DatabaseField>, encoding: Encoding, style: Style) -> String {
    if field.is_some_and(|f| f.kind == FieldKind::Multimedia) {
        // A picture id (`Database::record_picture`): the record shows the picture, not text.
        return String::new();
    }
    let (Some(field), Some(number)) = (field, value.shown().number()) else {
        return write(value, encoding, style);
    };
    let is_date = field.kind == FieldKind::Date || (field.kind.is_computed() && field.result_kind == 2);
    if is_date {
        if let Some((year, month, day)) = date_from_days(number) {
            return match style {
                Style::Csv => format!("{year:04}-{month:02}-{day:02}"),
                Style::Text => format!("{month:02}/{day:02}/{year:04}"),
            };
        }
    }
    let is_time = field.kind == FieldKind::Time || (field.kind.is_computed() && field.result_kind == 3);
    if is_time {
        return time_of_day(number);
    }
    if field.kind == FieldKind::Checkbox {
        // libmwaw's text spells checkboxes in lower case (its sheets' booleans in upper case).
        let checked = if number == 0.0 { "FALSE" } else { "TRUE" };
        return match style {
            Style::Csv => checked.into(),
            Style::Text => checked.to_ascii_lowercase(),
        };
    }
    if matches!(field.kind, FieldKind::PopupMenu | FieldKind::RadioButtons) && number.fract() == 0.0 {
        // Whole numbers from 1 to the number of choices pick a choice.
        let choice = (number >= 1.0)
            .then(|| {
                field
                    .choices
                    .iter()
                    .zip(1u16..)
                    .find(|(_, n)| (f64::from(*n) - number).abs() < 0.5)
            })
            .flatten();
        if let Some((choice, _)) = choice {
            return encoding.decode(choice);
        }
    }
    write(value, encoding, style)
}

/// The text AppleWorks shows for an error result's stored code: 2 is a division by zero
/// (`Financial Statement Analysis` prints `#DIV/0!`); no file has another code yet.
#[must_use]
pub fn error_text(code: u8) -> &'static str {
    match code {
        2 => "#DIV/0!",
        _ => "#ERROR!",
    }
}

/// The fraction of a day as `HH:MM:SS` (whole days are dropped), seconds rounded.
fn time_of_day(days: f64) -> String {
    // Exact enough: at most 86 400 seconds.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let seconds = (days.rem_euclid(1.0) * 86_400.0).round() as u32 % 86_400;
    format!(
        "{:02}:{:02}:{:02}",
        seconds / 3600,
        seconds / 60 % 60,
        seconds % 60
    )
}

fn write(value: &CellValue, encoding: Encoding, style: Style) -> String {
    match value {
        CellValue::Number { value, .. } => match style {
            Style::Csv => exact_number(*value),
            Style::Text => general_number(*value),
        },
        CellValue::Text(bytes) => encoding.decode(bytes).replace('\r', "\n"),
        CellValue::Boolean(true) => "TRUE".into(),
        CellValue::Boolean(false) => "FALSE".into(),
        CellValue::Error(code) => error_text(*code).into(),
        CellValue::Formula {
            cached: Some(cached), ..
        } => write(cached, encoding, style),
        CellValue::Formula { text, .. } => text.clone().unwrap_or_default(),
        CellValue::Blank | CellValue::Unknown { .. } => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::{csv_line, csv_value, time_of_day, CellValue, Encoding};

    #[test]
    fn booleans_and_formulas_without_a_saved_result() {
        assert_eq!(csv_value(&CellValue::Boolean(true), Encoding::MacRoman), "TRUE");
        let formula = CellValue::Formula {
            tokens: vec![],
            expr: None,
            text: Some("=A1+1".into()),
            cached: None,
        };
        assert_eq!(csv_value(&formula, Encoding::MacRoman), "=A1+1");
    }

    #[test]
    fn writes_the_time_of_day() {
        assert_eq!(time_of_day(0.6875), "16:30:00");
        assert_eq!(time_of_day(2247.0), "00:00:00");
        assert_eq!(time_of_day(0.071_527_777_8), "01:43:00");
    }

    #[test]
    fn quotes_only_when_needed() {
        let fields = ["a".to_string(), "b,c".into(), "say \"hi\"".into(), String::new()];
        assert_eq!(csv_line(&fields), "a,\"b,c\",\"say \"\"hi\"\"\",\n");
    }
}
