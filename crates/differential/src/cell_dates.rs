//! Dates and times as libmwaw and `cwk table` print them, as day numbers since
//! 1904-01-01 and fractions of a day.

/// `HH:MM:SS` or `H:MM AM` as a fraction of a day.
pub fn time_of_day(cell: &str) -> Option<f64> {
    let (clock, pm) = match cell.rsplit_once(' ') {
        Some((clock, "AM")) => (clock, Some(false)),
        Some((clock, "PM")) => (clock, Some(true)),
        _ => (cell, None),
    };
    let parts: Vec<u32> = clock.split(':').map(|p| p.parse().ok()).collect::<Option<_>>()?;
    let (hour, minute, second) = match parts[..] {
        [h, m] => (h, m, 0),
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

/// `YYYY-MM-DD`, `MM/DD/YY(YY)` or `Month D, YYYY` as days since 1904-01-01, counted with
/// the year taken within its century (2000 + year mod 100): libmwaw's CSV writes two-digit
/// years (`01/01/04` for 2004, `12/01/89` for 2089), so the century cannot be compared.
pub fn date_days(cell: &str) -> Option<f64> {
    let (year, month, day) = if let Some((y, rest)) = cell.split_once('-').filter(|(y, _)| y.len() == 4) {
        let (m, d) = rest.split_once('-')?;
        (y.parse().ok()?, m.parse().ok()?, d.parse().ok()?)
    } else if cell.matches('/').count() == 2 {
        let mut parts = cell.split('/');
        let (m, d, y) = (parts.next()?, parts.next()?, parts.next()?);
        (full_year(y)?, m.parse().ok()?, d.parse().ok()?)
    } else {
        word_date(cell)?
    };
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }
    let year = 2000 + year.rem_euclid(100);
    // Exact: day counts are small whole numbers.
    #[allow(clippy::cast_precision_loss)]
    Some((days_from_civil(year, month, day) - days_from_civil(1904, 1, 1)) as f64)
}

/// A two-digit or four-digit year (two digits: only the year within the century counts).
fn full_year(text: &str) -> Option<i64> {
    let year: i64 = text.parse().ok()?;
    matches!(text.len(), 2 | 4).then_some(year)
}

/// `July 07, 97`, `January 19, 1998`, `Mon, Jan 19 98`, `Monday, January 19 1998`: an
/// optional weekday, a month name or its first three letters, the day and the year.
fn word_date(cell: &str) -> Option<(i64, u32, u32)> {
    let words: Vec<&str> = cell.split([' ', ',']).filter(|w| !w.is_empty()).collect();
    let at = words.iter().position(|w| month_number(w).is_some())?;
    let [month, day, year] = words.get(at..at + 3)? else {
        return None;
    };
    (words.len() == at + 3 && at <= 1).then_some(())?;
    Some((full_year(year)?, month_number(month)?, day.parse().ok()?))
}

fn month_number(word: &str) -> Option<u32> {
    let lower = word.to_ascii_lowercase();
    let index = MONTHS
        .iter()
        .position(|m| *m == lower || (lower.len() == 3 && m.starts_with(&lower)))?;
    u32::try_from(index + 1).ok()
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
