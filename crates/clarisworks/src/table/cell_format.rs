//! Spreadsheet cell formats: how a number is shown (general, currency, percent,
//! scientific, fixed, five date and four time formats), digits, thousands separators,
//! negative numbers in parentheses, horizontal alignment, wrap and lock.
//!
//! Generations 4–6 keep the formats in the `CELL` list of the style zone; a cell names a
//! style (lookup id), whose definition names the format. Generations 1–3 store the format
//! code in the cell header. Sources: libmwaw `ClarisWksStyleManager::readCellStyles`,
//! `ClarisWksDbaseContent::readRecordSS` / `readRecordSSV1` (codes and the date and time
//! patterns); layout in `docs/format/tables.md#cell-formats`.

use crate::byte_reader::ByteReader;
use crate::style::RecordList;
use serde::Serialize;

/// The five date formats, as libmwaw writes them (`strftime` patterns).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum DateFormat {
    /// `%m/%d/%y`: 01/19/98.
    Numeric,
    /// `%B %d, %y`: January 19, 98.
    MonthNameShortYear,
    /// `%B %d, %Y`: January 19, 1998.
    MonthName,
    /// `%a, %b %d %y`: Mon, Jan 19 98.
    AbbreviatedWeekday,
    /// `%A, %B %d %Y`: Monday, January 19 1998.
    Weekday,
}

/// The four time formats.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum TimeFormat {
    /// `%I:%M %p`: 04:30 PM.
    HourMinute12,
    /// `%I:%M:%S %p`.
    HourMinuteSecond12,
    /// `%H:%M`: 16:30.
    HourMinute24,
    /// `%H:%M:%S`.
    HourMinuteSecond24,
}

/// How a cell's number is shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum NumberFormat {
    /// General (as typed).
    General,
    /// Currency.
    Currency,
    /// Percent.
    Percent,
    /// Scientific.
    Scientific,
    /// Fixed decimal places.
    Fixed,
    /// A date.
    Date(DateFormat),
    /// A time.
    Time(TimeFormat),
    /// A code libmwaw does not name (v4–6: 10 and 11); shown as general.
    Other(u8),
}

/// Horizontal alignment of a cell.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Default)]
pub enum CellAlignment {
    /// Text left, numbers right.
    #[default]
    General,
    /// Left.
    Left,
    /// Centred.
    Center,
    /// Right.
    Right,
}

/// One cell format.
// The flags are independent yes/no settings of the file, not a state machine.
#[allow(clippy::struct_excessive_bools)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct CellFormat {
    /// How the number is shown.
    pub number: NumberFormat,
    /// Decimal places for currency, percent, scientific and fixed.
    pub digits: u8,
    /// Thousands separators.
    pub thousands: bool,
    /// Negative numbers in parentheses.
    pub negative_in_parentheses: bool,
    /// Horizontal alignment.
    pub alignment: CellAlignment,
    /// Text wraps inside the cell.
    pub wrap: bool,
    /// Locked against editing.
    pub locked: bool,
}

impl Default for CellFormat {
    fn default() -> Self {
        CellFormat {
            number: NumberFormat::General,
            digits: 2,
            thousands: false,
            negative_in_parentheses: false,
            alignment: CellAlignment::General,
            wrap: false,
            locked: false,
        }
    }
}

/// A v4–6 format code (libmwaw `readRecordSS`).
#[must_use]
pub fn number_format_v4(code: u8) -> NumberFormat {
    match code {
        12 => NumberFormat::Time(TimeFormat::HourMinute24),
        13 => NumberFormat::Time(TimeFormat::HourMinuteSecond24),
        14 => NumberFormat::Time(TimeFormat::HourMinute12),
        15 => NumberFormat::Time(TimeFormat::HourMinuteSecond12),
        other => common_format(other),
    }
}

/// A v1–3 format code (libmwaw `readRecordSSV1`: the times come in another order).
#[must_use]
pub fn number_format_v1(code: u8) -> NumberFormat {
    match code {
        10 => NumberFormat::Time(TimeFormat::HourMinute12),
        11 => NumberFormat::Time(TimeFormat::HourMinuteSecond12),
        12 => NumberFormat::Time(TimeFormat::HourMinute24),
        13 => NumberFormat::Time(TimeFormat::HourMinuteSecond24),
        other => common_format(other),
    }
}

fn common_format(code: u8) -> NumberFormat {
    match code {
        0 => NumberFormat::General,
        1 => NumberFormat::Currency,
        2 => NumberFormat::Percent,
        3 => NumberFormat::Scientific,
        4 => NumberFormat::Fixed,
        5 => NumberFormat::Date(DateFormat::Numeric),
        6 => NumberFormat::Date(DateFormat::MonthNameShortYear),
        7 => NumberFormat::Date(DateFormat::MonthName),
        8 => NumberFormat::Date(DateFormat::AbbreviatedWeekday),
        9 => NumberFormat::Date(DateFormat::Weekday),
        other => NumberFormat::Other(other),
    }
}

/// Smallest `CELL` record libmwaw reads.
const MIN_RECORD: usize = 18;

/// The `CELL` list; empty when a record is too short (ids are positions).
#[must_use]
pub fn parse_cell_formats(list: &RecordList) -> Vec<CellFormat> {
    list.records
        .iter()
        .map(|record| parse_record(record))
        .collect::<Option<Vec<_>>>()
        .unwrap_or_default()
}

fn parse_record(record: &[u8]) -> Option<CellFormat> {
    if record.len() < MIN_RECORD {
        return None;
    }
    let r = ByteReader::new(record);
    let flag = |at: usize| r.u8_at(at).map(|b| b == 1);
    Some(CellFormat {
        number: number_format_v4(r.u8_at(10)?),
        digits: r.u8_at(11)?,
        alignment: match r.u8_at(12)? {
            1 => CellAlignment::Left,
            2 => CellAlignment::Center,
            3 => CellAlignment::Right,
            _ => CellAlignment::General,
        },
        thousands: flag(14)?,
        negative_in_parentheses: flag(15)?,
        wrap: flag(16)?,
        locked: flag(17)?,
    })
}

/// The format a v1–3 cell header stores: format code in the low nibble of the first
/// byte; flags 0x08 thousands, 0x04 parentheses, 0x02 locked; digits in the high nibble.
#[must_use]
pub fn early_cell_format(head: u8, flags: u8) -> CellFormat {
    CellFormat {
        number: number_format_v1(head & 0x0f),
        digits: flags >> 4,
        thousands: flags & 0x08 != 0,
        negative_in_parentheses: flags & 0x04 != 0,
        locked: flags & 0x02 != 0,
        ..CellFormat::default()
    }
}
