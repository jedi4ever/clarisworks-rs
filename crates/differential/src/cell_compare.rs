//! Compares one exported cell with libmwaw's: numbers numerically (libmwaw
//! writes `%g`, currency, percent, date and time formats), booleans without
//! case, text exactly except line breaks (libmwaw's CSV drops them).

use crate::cell_dates::{date_days, time_of_day};

/// A cell reduced to what is compared.
#[derive(Debug, Clone, PartialEq)]
pub enum Normal {
    Empty,
    /// The value and how far the printed form may be from it.
    Number {
        value: f64,
        tolerance: f64,
    },
    Text(String),
}

const RELATIVE: f64 = 6e-6;
/// Slack on "half the last printed digit" for binary rounding (59.5 printed as `60`).
const ROUNDING_SLACK: f64 = 1.0 + 1e-9;

pub fn normalise(cell: &str) -> Normal {
    if cell.is_empty() {
        return Normal::Empty;
    }
    // libmwaw writes an error result as a NaN; ours as AppleWorks shows it (`#DIV/0!`).
    if cell == "nan" || (cell.starts_with('#') && cell.ends_with('!')) {
        return Normal::Text("#ERROR!".into());
    }
    if cell.eq_ignore_ascii_case("true") || cell.eq_ignore_ascii_case("false") {
        return Normal::Text(cell.to_ascii_lowercase());
    }
    if let Some(day_fraction) = time_of_day(cell) {
        return Normal::Number {
            value: day_fraction,
            tolerance: 0.6 / 86_400.0,
        };
    }
    if let Some(days) = date_days(cell) {
        // libmwaw rounds a date with a time of day to the nearest day; ClarisWorks shows the
        // day (docs/learnings/upstream-issues.md), so whole days may be one apart.
        return Normal::Number {
            value: days,
            tolerance: 1.0,
        };
    }
    let flat: String = cell.chars().filter(|c| !matches!(c, '\n' | '\r')).collect();
    match number(cell) {
        Some((value, tolerance)) => Normal::Number { value, tolerance },
        None => Normal::Text(flat),
    }
}

/// Same value: equal texts, or numbers within both printing tolerances.
pub fn same(ours: &str, theirs: &str) -> bool {
    match (normalise(ours), normalise(theirs)) {
        (
            Normal::Number {
                value: a,
                tolerance: ta,
            },
            Normal::Number {
                value: b,
                tolerance: tb,
            },
        ) => {
            let scale = a.abs().max(b.abs());
            (a - b).abs() <= (ta.max(tb) * ROUNDING_SLACK).max(scale * RELATIVE)
        }
        (a, b) => a == b,
    }
}

/// `-12.5`, `$1,234.00`, `1.2e+06`, `37.5%`; tolerance = half the last printed digit.
fn number(cell: &str) -> Option<(f64, f64)> {
    if let Some(inner) = cell.strip_prefix('(').and_then(|c| c.strip_suffix(')')) {
        return number(inner).map(|(value, tolerance)| (-value, tolerance));
    }
    let (body, percent) = match cell.strip_suffix('%') {
        Some(body) => (body, true),
        None => (cell, false),
    };
    let body: String = body.chars().filter(|c| !matches!(c, '$' | ',')).collect();
    if body.is_empty()
        || !body
            .chars()
            .all(|c| c.is_ascii_digit() || matches!(c, '.' | '-' | '+' | 'e' | 'E'))
    {
        return None;
    }
    let value: f64 = body.parse().ok()?;
    let decimals = if body.contains(['e', 'E']) {
        0
    } else {
        body.split_once('.').map_or(0, |(_, d)| d.len())
    };
    let tolerance = 0.5 * 10f64.powi(-i32::try_from(decimals).ok()?);
    let tolerance = if body.contains(['e', 'E']) { 0.0 } else { tolerance };
    Some(if percent {
        (value / 100.0, tolerance / 100.0)
    } else {
        (value, tolerance)
    })
}

#[cfg(test)]
mod tests {
    use super::same;

    #[test]
    fn compares_numbers_as_printed() {
        assert!(same("376.11237", "376.112"));
        assert!(same("4513.341494", "$4,513.34"));
        assert!(same("0.375", "37.5%"));
        assert!(same("1234567", "1.23457e+06"));
        assert!(!same("376.2", "376.112"));
    }

    #[test]
    fn compares_dates_and_text() {
        assert!(same("1998-05-15", "05/15/98"));
        assert!(same("1994-08-15", "August 15, 1994"));
        assert!(same("Ann", "Ann"));
        assert!(!same("Ann ", "Ann"));
        assert!(!same("", "0"));
        assert!(same("TRUE", "true"));
        assert!(same("#DIV/0!", "nan"));
        assert!(same("a\nb", "ab"));
        assert!(same("0.6875", "16:30:00"));
        assert!(same("0.625", "3:00 PM"));
        assert!(same("(5.0)", "-5"));
        assert!(same("($1,000.00)", "-1000"));
        assert!(same("60%", "59.5%"));
        assert!(same("July 07, 97", "07/07/97"));
        assert!(same("Sunday, January 18 1998", "01/18/98"));
        assert!(same("Mon, Jan 19 98", "01/19/98"));
        assert!(same("07/07/97", "07/08/97"));
        assert!(!same("07/07/97", "07/09/97"));
    }

    #[test]
    fn a_two_digit_year_matches_any_century() {
        // libmwaw's CSV writes two-digit years: `01/01/04` for 2004 (LibreOffice
        // `ClarisWorks_DB_5.0`), `12/01/89` for 2089.
        assert!(same("2004-01-01", "01/01/04"));
        assert!(same("2089-12-01", "12/01/89"));
        assert!(!same("2089-12-02", "12/04/89"));
    }
}
