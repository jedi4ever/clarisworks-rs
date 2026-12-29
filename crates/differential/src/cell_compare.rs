//! Compares one exported cell with libmwaw's: numbers numerically (libmwaw
//! writes `%g`, currency, percent, date and time formats), booleans without
//! case, text exactly except line breaks (libmwaw's CSV drops them).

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

pub fn normalise(cell: &str) -> Normal {
    if cell.is_empty() {
        return Normal::Empty;
    }
    // libmwaw writes an error result as a NaN.
    if cell == "nan" || cell == "#ERROR!" {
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
        return Normal::Number {
            value: days,
            tolerance: 0.0,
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
            (a - b).abs() <= ta.max(tb).max(scale * RELATIVE)
        }
        (a, b) => a == b,
    }
}

/// `-12.5`, `$1,234.00`, `1.2e+06`, `37.5%`; tolerance = half the last printed digit.
fn number(cell: &str) -> Option<(f64, f64)> {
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

/// `HH:MM:SS` or `H:MM AM` as a fraction of a day.
fn time_of_day(cell: &str) -> Option<f64> {
    let (clock, pm) = match cell.rsplit_once(' ') {
        Some((clock, "AM")) => (clock, Some(false)),
        Some((clock, "PM")) => (clock, Some(true)),
        _ => (cell, None),
    };
    let parts: Vec<u32> = clock.split(':').map(|p| p.parse().ok()).collect::<Option<_>>()?;
    let (hour, minute, second) = match parts[..] {
        [h, m] if pm.is_some() => (h, m, 0),
        [h, m, s] => (h, m, s),
        _ => return None,
    };
    let hour = match pm {
        Some(pm) => hour % 12 + if pm { 12 } else { 0 },
        None => hour,
    };
    (hour < 24 && minute < 60 && second < 60)
        .then(|| f64::from(hour * 3600 + minute * 60 + second) / 86_400.0)
}

const MONTHS: [&str; 12] = [
    "january",
    "february",
    "march",
    "april",
    "may",
    "june",
    "july",
    "august",
    "september",
    "october",
    "november",
    "december",
];

/// `YYYY-MM-DD`, `MM/DD/YY(YY)` or `Month D, YYYY` as days since 1904-01-01.
fn date_days(cell: &str) -> Option<f64> {
    let (year, month, day) = if let Some((y, rest)) = cell.split_once('-').filter(|(y, _)| y.len() == 4) {
        let (m, d) = rest.split_once('-')?;
        (y.parse().ok()?, m.parse().ok()?, d.parse().ok()?)
    } else if cell.matches('/').count() == 2 {
        let mut parts = cell.split('/');
        let (m, d, y) = (parts.next()?, parts.next()?, parts.next()?);
        let year: i64 = y.parse().ok()?;
        let year = match y.len() {
            2 if year < 4 => 2000 + year,
            2 => 1900 + year,
            4 => year,
            _ => return None,
        };
        (year, m.parse().ok()?, d.parse().ok()?)
    } else {
        let (month_day, year) = cell.split_once(", ")?;
        let (month, day) = month_day.split_once(' ')?;
        let month = MONTHS.iter().position(|m| m.eq_ignore_ascii_case(month))? + 1;
        (year.parse().ok()?, u32::try_from(month).ok()?, day.parse().ok()?)
    };
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }
    // Exact: day counts are small whole numbers.
    #[allow(clippy::cast_precision_loss)]
    Some((days_from_civil(year, month, day) - days_from_civil(1904, 1, 1)) as f64)
}

/// Days since 1970-01-01 (Hinnant's algorithm).
fn days_from_civil(year: i64, month: u32, day: u32) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let year_of_era = year.rem_euclid(400);
    let month = i64::from(month);
    let day_of_year = (153 * (if month > 2 { month - 3 } else { month + 9 }) + 2) / 5 + i64::from(day) - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    era * 146_097 + day_of_era - 719_468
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
        assert!(same("a\nb", "ab"));
        assert!(same("0.6875", "16:30:00"));
        assert!(same("0.625", "3:00 PM"));
    }
}
