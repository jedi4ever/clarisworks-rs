//! Numbers written in a cell format, two ways: as ClarisWorks shows them (`shown_number`:
//! CSV, PDF, HTML) and as libmwaw's text output writes them (`libmwaw_text_number`, so
//! `cwk text` stays comparable with `mwaw2text`).

use super::cell_format::{CellFormat, DateFormat, NumberFormat, TimeFormat};
use super::number_format::{date_from_days, general_number};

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

/// `value` as the cell shows it; `None` for the general format (the caller picks).
#[must_use]
pub fn shown_number(value: f64, format: CellFormat) -> Option<String> {
    let digits = usize::from(format.digits.min(15));
    let text = match format.number {
        NumberFormat::General | NumberFormat::Other(_) => return None,
        NumberFormat::Currency => signed(value, format, |v| {
            format!("${}", fixed(v, digits, format.thousands))
        }),
        NumberFormat::Percent => signed(value, format, |v| {
            format!("{}%", fixed(v * 100.0, digits, format.thousands))
        }),
        NumberFormat::Fixed => signed(value, format, |v| fixed(v, digits, format.thousands)),
        NumberFormat::Scientific => signed(value, format, |v| scientific(v, digits)),
        NumberFormat::Date(date) => date_text(value, date)?,
        NumberFormat::Time(time) => time_text(value, time),
    };
    Some(text)
}

/// A general-format number as a cell shows it: whole numbers in full (below 10^15), others
/// with up to ten significant digits, scientific notation only for very large or small ones.
#[must_use]
pub fn shown_general(value: f64) -> String {
    if value.fract() == 0.0 && value.abs() < 1e15 {
        return format!("{value:.0}");
    }
    let exponent: f64 = if value == 0.0 {
        0.0
    } else {
        value.abs().log10().floor()
    };
    if !(-5.0..15.0).contains(&exponent) {
        return general_number(value);
    }
    // 0 ≤ 9 − exponent ≤ 14: a small whole number.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let decimals = (9.0 - exponent).max(0.0) as usize;
    let text = format!("{value:.decimals$}");
    if text.contains('.') {
        text.trim_end_matches('0').trim_end_matches('.').to_string()
    } else {
        text
    }
}

/// A general-format number as the cell prints it: [`shown_general`], with `,` between
/// thousands when the format asks (emulator prints: `3,350` for a general cell with the
/// thousands flag, `6950` without).
#[must_use]
pub fn shown_general_in(value: f64, format: CellFormat) -> String {
    let text = shown_general(value);
    if !format.thousands || text.contains('e') {
        return text;
    }
    let (sign, digits) = text
        .strip_prefix('-')
        .map_or(("", text.as_str()), |rest| ("-", rest));
    let (whole, fraction) = digits
        .split_once('.')
        .map_or((digits, None), |(w, f)| (w, Some(f)));
    let grouped = fixed(whole.parse().unwrap_or(0.0), 0, true);
    match fraction {
        Some(fraction) => format!("{sign}{grouped}.{fraction}"),
        None => format!("{sign}{grouped}"),
    }
}

/// `value` the way libmwaw's text output writes this format: `%g` with a `%` or `$`
/// suffix, dates as `MM/DD/YYYY`, times as `HH:MM:SS`; `None` for general.
#[must_use]
pub fn libmwaw_text_number(value: f64, format: CellFormat) -> Option<String> {
    match format.number {
        NumberFormat::Currency => Some(format!("{}$", general_number(value))),
        NumberFormat::Percent => Some(format!("{}%", general_number(value * 100.0))),
        NumberFormat::Date(_) => {
            date_from_days(value.floor()).map(|(y, m, d)| format!("{m:02}/{d:02}/{y:04}"))
        }
        NumberFormat::Time(_) => Some(time_text(value, TimeFormat::HourMinuteSecond24)),
        _ => None,
    }
}

/// Negative numbers with a minus sign or in parentheses.
fn signed(value: f64, format: CellFormat, body: impl Fn(f64) -> String) -> String {
    if value < 0.0 {
        if format.negative_in_parentheses {
            format!("({})", body(-value))
        } else {
            format!("-{}", body(-value))
        }
    } else {
        body(value)
    }
}

/// `digits` decimals, optionally with `,` between thousands.
fn fixed(value: f64, digits: usize, thousands: bool) -> String {
    let text = format!("{value:.digits$}");
    if !thousands {
        return text;
    }
    let (whole, fraction) = text
        .split_once('.')
        .map_or((text.as_str(), None), |(w, f)| (w, Some(f)));
    let mut grouped = String::new();
    for (index, digit) in whole.chars().enumerate() {
        if index > 0 && (whole.len() - index) % 3 == 0 {
            grouped.push(',');
        }
        grouped.push(digit);
    }
    match fraction {
        Some(fraction) => format!("{grouped}.{fraction}"),
        None => grouped,
    }
}

/// `1.23e+03`: `digits` decimals, a signed exponent of at least two digits.
fn scientific(value: f64, digits: usize) -> String {
    let text = format!("{value:.digits$e}");
    let (mantissa, exponent) = text.split_once('e').unwrap_or((&text, "0"));
    let exponent: i32 = exponent.parse().unwrap_or(0);
    let sign = if exponent < 0 { '-' } else { '+' };
    format!("{mantissa}e{sign}{:02}", exponent.abs())
}

fn date_text(days: f64, format: DateFormat) -> Option<String> {
    let whole = days.floor();
    let (year, month, day) = date_from_days(whole)?;
    let month_name = MONTHS[(month as usize).saturating_sub(1) % 12];
    // 1904-01-01 was a Friday (weekday 5).
    #[allow(clippy::cast_possible_truncation)] // |whole| ≤ 3e6, checked by date_from_days.
    let weekday = WEEKDAYS[(whole as i64 + 5).rem_euclid(7) as usize];
    let short_year = year.rem_euclid(100);
    Some(match format {
        DateFormat::Numeric => format!("{month:02}/{day:02}/{short_year:02}"),
        DateFormat::MonthNameShortYear => format!("{month_name} {day:02}, {short_year:02}"),
        DateFormat::MonthName => format!("{month_name} {day:02}, {year}"),
        DateFormat::AbbreviatedWeekday => {
            format!("{}, {} {day:02} {short_year:02}", &weekday[..3], &month_name[..3])
        }
        DateFormat::Weekday => format!("{weekday}, {month_name} {day:02} {year}"),
    })
}

fn time_text(days: f64, format: TimeFormat) -> String {
    // At most 86 400 seconds: exact.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let seconds = (days.rem_euclid(1.0) * 86_400.0).round() as u32 % 86_400;
    let (hour, minute, second) = (seconds / 3600, seconds / 60 % 60, seconds % 60);
    let (hour12, half) = (
        if hour % 12 == 0 { 12 } else { hour % 12 },
        if hour < 12 { "AM" } else { "PM" },
    );
    match format {
        TimeFormat::HourMinute12 => format!("{hour12:02}:{minute:02} {half}"),
        TimeFormat::HourMinuteSecond12 => format!("{hour12:02}:{minute:02}:{second:02} {half}"),
        TimeFormat::HourMinute24 => format!("{hour:02}:{minute:02}"),
        TimeFormat::HourMinuteSecond24 => format!("{hour:02}:{minute:02}:{second:02}"),
    }
}

#[cfg(test)]
#[path = "cell_display_test.rs"]
mod tests;
