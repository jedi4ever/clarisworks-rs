//! Dates and times as AppleWorks prints them in a spreadsheet cell (`Cell::shown_text`,
//! PDF/HTML).
//!
//! The five date formats print as `8/2/01`, `Jul 7, 1997`, `July 7, 1997`,
//! `Mon, Jul 7, 1997` and `Monday, July 7, 1997`: day and month without zero padding, the
//! short format with a two-digit year, the others with four (ClarisWorks' Format > Number
//! dialog). Emulator prints of the public stationery confirm the numeric, short-month and
//! weekday spellings (Accounts Payable Aging, Checkbook Balancer, Weekly Planner); CSV keeps
//! the patterns libmwaw uses (`cell_display`).

use super::cell_display::shown_number;
use super::cell_format::{CellFormat, DateFormat, NumberFormat, TimeFormat};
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

/// `value` as the cell prints it: dates and times as AppleWorks spells them, other formats
/// as [`shown_number`]; `None` for the general format. Codes 10 and 11 (not named by
/// libmwaw) print as 12-hour times (`7:00 AM`, Weekly Planner); no printed hour has a
/// leading zero (public prints: 380 times, none padded).
#[must_use]
pub fn printed_number(value: f64, format: CellFormat) -> Option<String> {
    match format.number {
        NumberFormat::Date(date) => printed_date(value, date),
        NumberFormat::Time(time) => Some(printed_time(value, time)),
        NumberFormat::Other(10) => Some(printed_time(value, TimeFormat::HourMinute12)),
        NumberFormat::Other(11) => Some(printed_time(value, TimeFormat::HourMinuteSecond12)),
        _ => shown_number(value, format),
    }
}

/// The time of day of `days` (its fraction) without a leading zero on the hour.
fn printed_time(days: f64, format: TimeFormat) -> String {
    // At most 86 400 seconds: exact.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let seconds = (days.rem_euclid(1.0) * 86_400.0).round() as u32 % 86_400;
    let (hour, minute, second) = (seconds / 3600, seconds / 60 % 60, seconds % 60);
    let hour12 = if hour % 12 == 0 { 12 } else { hour % 12 };
    let half = if hour < 12 { "AM" } else { "PM" };
    match format {
        TimeFormat::HourMinute12 => format!("{hour12}:{minute:02} {half}"),
        TimeFormat::HourMinuteSecond12 => format!("{hour12}:{minute:02}:{second:02} {half}"),
        TimeFormat::HourMinute24 => format!("{hour}:{minute:02}"),
        TimeFormat::HourMinuteSecond24 => format!("{hour}:{minute:02}:{second:02}"),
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

impl DateFormat {
    /// A calendar day (`month` 1–12) as AppleWorks prints it in this format (date fields of
    /// the text, Preferences > Text > Date Format); `None` for an invalid day.
    #[must_use]
    pub fn print_day(self, year: i32, month: u8, day: u8) -> Option<String> {
        if !(1..=12).contains(&month) || !(1..=31).contains(&day) {
            return None;
        }
        // Days since 1970-01-01 (proleptic Gregorian), then since 1904-01-01.
        let (y, m) = (i64::from(year) - i64::from(month <= 2), i64::from(month));
        let era = y.div_euclid(400);
        let year_of_era = y - era * 400;
        let day_of_year = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + i64::from(day) - 1;
        let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
        let since_1970 = era * 146_097 + day_of_era - 719_468;
        #[allow(clippy::cast_precision_loss)] // a calendar day: far below 2^52
        printed_date((since_1970 + 24_107) as f64, self)
    }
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

    #[test]
    fn prints_times_without_a_leading_zero_and_codes_10_11_as_12_hour_times() {
        // Weekly Planner (emulator print): code 10 cells "7:00 AM", "12:00 PM", "6:00 PM",
        // code 12 cells "7:30", "12:30", "1:00"; no printed time has a leading zero.
        let format = |number| CellFormat {
            number,
            ..CellFormat::default()
        };
        let print = |value: f64, number| printed_number(value, format(number)).unwrap();
        assert_eq!(print(7.0 / 24.0, NumberFormat::Other(10)), "7:00 AM");
        assert_eq!(print(0.5, NumberFormat::Other(10)), "12:00 PM");
        assert_eq!(
            print(0.75 + 1.0 / 86_400.0, NumberFormat::Other(11)),
            "6:00:01 PM"
        );
        assert_eq!(
            print(1.0 / 24.0, NumberFormat::Time(TimeFormat::HourMinute24)),
            "1:00"
        );
        assert_eq!(
            print(0.75, NumberFormat::Time(TimeFormat::HourMinuteSecond24)),
            "18:00:00"
        );
        assert_eq!(
            print(0.3125, NumberFormat::Time(TimeFormat::HourMinute12)),
            "7:30 AM"
        );
        assert_eq!(
            print(0.0, NumberFormat::Time(TimeFormat::HourMinuteSecond12)),
            "12:00:00 AM"
        );
    }

    #[test]
    fn prints_a_calendar_day_as_a_date_field() {
        assert_eq!(
            DateFormat::Weekday.print_day(1997, 7, 7).as_deref(),
            Some("Monday, July 7, 1997")
        );
        let print = |format: DateFormat| format.print_day(2026, 12, 29).unwrap();
        assert_eq!(print(DateFormat::MonthName), "December 29, 2026");
        assert_eq!(print(DateFormat::AbbreviatedWeekday), "Tue, Dec 29, 2026");
        assert_eq!(print(DateFormat::Numeric), "12/29/26");
        assert_eq!(
            DateFormat::Numeric.print_day(2024, 2, 29).as_deref(),
            Some("2/29/24")
        );
        assert_eq!(
            DateFormat::Numeric.print_day(1904, 1, 1).as_deref(),
            Some("1/1/04")
        );
        assert_eq!(DateFormat::Numeric.print_day(2026, 13, 1), None);
    }
}
