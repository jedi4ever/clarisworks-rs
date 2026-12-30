//! Number and date writing: C's `%g` (what libmwaw's text output uses) and
//! calendar dates from the 1904 day count.

/// `value` the way C's `%g` (six significant digits) writes it.
#[must_use]
pub fn general_number(value: f64) -> String {
    if value == 0.0 {
        return "0".into();
    }
    if !value.is_finite() {
        return value.to_string();
    }
    let scientific = format!("{value:.5e}");
    let (mantissa, exponent) = scientific.split_once('e').unwrap_or((&scientific, "0"));
    let exponent: i32 = exponent.parse().unwrap_or(0);
    if !(-4..6).contains(&exponent) {
        let sign = if exponent < 0 { '-' } else { '+' };
        return format!("{}e{sign}{:02}", trim_zeros(mantissa), exponent.abs());
    }
    let decimals = usize::try_from(5 - exponent).unwrap_or(0);
    trim_zeros(&format!("{value:.decimals$}")).to_string()
}

fn trim_zeros(number: &str) -> &str {
    if number.contains('.') {
        number.trim_end_matches('0').trim_end_matches('.')
    } else {
        number
    }
}

/// Shortest text that reads back as the same `f64` (`42`, `0.1`, `-3.5`).
#[must_use]
pub fn exact_number(value: f64) -> String {
    format!("{value}")
}

/// A whole day count since 1904-01-01 as (year, month, day); `None` for
/// fractional or absurd values.
#[must_use]
pub fn date_from_days(days: f64) -> Option<(i64, u32, u32)> {
    if days.fract() != 0.0 || days.abs() > 3_000_000.0 {
        return None;
    }
    // Exact: |days| is a small whole number.
    #[allow(clippy::cast_possible_truncation)]
    let days = days as i64 + DAYS_1970_TO_1904;
    Some(civil_from_days(days))
}

/// Days from 1970-01-01 back to 1904-01-01.
const DAYS_1970_TO_1904: i64 = -24_107;

/// Gregorian date of a day count since 1970-01-01 (Hinnant's algorithm).
fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let day_of_era = z.rem_euclid(146_097);
    let year_of_era = (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let shifted_month = (5 * day_of_year + 2) / 153;
    let day = u32::try_from(day_of_year - (153 * shifted_month + 2) / 5 + 1).unwrap_or(1);
    let month = u32::try_from(if shifted_month < 10 {
        shifted_month + 3
    } else {
        shifted_month - 9
    })
    .unwrap_or(1);
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    (year, month, day)
}

#[cfg(test)]
mod tests {
    use super::{date_from_days, general_number};

    #[test]
    fn writes_six_significant_digits_like_printf() {
        assert_eq!(general_number(376.112_345), "376.112");
        assert_eq!(general_number(35000.0), "35000");
        assert_eq!(general_number(0.020_833_33), "0.0208333");
        assert_eq!(general_number(1_234_567.0), "1.23457e+06");
        assert_eq!(general_number(0.000_012), "1.2e-05");
        assert_eq!(general_number(-2.5), "-2.5");
        assert_eq!(general_number(999_999.7), "1e+06");
        assert_eq!(general_number(f64::INFINITY), "inf");
        assert_eq!(general_number(f64::NAN), "NaN");
    }

    #[test]
    fn counts_days_from_1904() {
        assert_eq!(date_from_days(0.0), Some((1904, 1, 1)));
        assert_eq!(date_from_days(366.0), Some((1905, 1, 1)));
        assert_eq!(date_from_days(31_911.0), Some((1991, 5, 15)));
        assert_eq!(date_from_days(1.5), None);
    }
}
