//! Dates as AppleWorks prints them in a spreadsheet cell (`Cell::shown_text`, PDF/HTML).
//!
//! The five date formats print as `8/2/01`, `Jul 7, 1997`, `July 7, 1997`,
//! `Mon, Jul 7, 1997` and `Monday, July 7, 1997`: day and month without zero padding, the
//! short format with a two-digit year, the others with four (ClarisWorks' Format > Number
//! dialog). Emulator prints of the public stationery confirm the numeric, short-month and
//! weekday spellings (Accounts Payable Aging, Checkbook Balancer, Weekly Planner); CSV keeps
//! the patterns libmwaw uses (`cell_display`).

use super::cell_display::shown_number;
use super::cell_format::{CellFormat, DateFormat, NumberFormat};
use super::number_format::date_from_days;

const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];
const WEEKDAYS: [&str; 7] = [
    "Sunday",
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
];

/// `value` as the cell prints it: dates as AppleWorks spells them, other formats as
/// [`shown_number`]; `None` for the general format.
#[must_use]
pub fn printed_number(value: f64, format: CellFormat) -> Option<String> {
    match format.number {
        NumberFormat::Date(date) => printed_date(value, date),
        _ => shown_number(value, format),
    }
}

/// A day number (days since 1904-01-01) in one of the five date formats.
#[must_use]
pub fn printed_date(days: f64, format: DateFormat) -> Option<String> {
    let whole = days.floor();
    let (year, month, day) = date_from_days(whole)?;
    let name = MONTHS[(month as usize).saturating_sub(1) % 12];
    // 1904-01-01 was a Friday (weekday 5).
    #[allow(clippy::cast_possible_truncation)] // |whole| ≤ 3e6, checked by date_from_days.
    let weekday = WEEKDAYS[(whole as i64 + 5).rem_euclid(7) as usize];
    Some(match format {
        DateFormat::Numeric => format!("{month}/{day}/{:02}", year.rem_euclid(100)),
        DateFormat::MonthNameShortYear => format!("{} {day}, {year}", &name[..3]),
        DateFormat::MonthName => format!("{name} {day}, {year}"),
        DateFormat::AbbreviatedWeekday => format!("{}, {} {day}, {year}", &weekday[..3], &name[..3]),
        DateFormat::Weekday => format!("{weekday}, {name} {day}, {year}"),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prints_the_five_date_formats_without_padding() {
        // 1997-07-07, a Monday: 1904-01-01 + 34 156 days.
        let day = 34_156.0;
        let printed = |format| printed_date(day, format).unwrap();
        assert_eq!(printed(DateFormat::Numeric), "7/7/97");
        assert_eq!(printed(DateFormat::MonthNameShortYear), "Jul 7, 1997");
        assert_eq!(printed(DateFormat::MonthName), "July 7, 1997");
        assert_eq!(printed(DateFormat::AbbreviatedWeekday), "Mon, Jul 7, 1997");
        assert_eq!(printed(DateFormat::Weekday), "Monday, July 7, 1997");
    }
}
