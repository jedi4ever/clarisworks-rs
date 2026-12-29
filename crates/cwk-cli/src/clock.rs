//! The moment date and time fields show in `cwk pdf`, `cwk html` and `cwk serve`: the local
//! time of the machine, or `CWK_NOW` (`2026-07-03T09:05:00`, local wall-clock time) for
//! reproducible output (ADR 0024).

use clarisworks_render::{ConversionTime, RenderOptions};
use jiff::civil::DateTime;

/// The environment variable that fixes the conversion moment.
pub const NOW_VARIABLE: &str = "CWK_NOW";

/// Render options with the conversion moment; `Err` for an unreadable `CWK_NOW`.
pub fn render_options() -> Result<RenderOptions, String> {
    let now = match std::env::var(NOW_VARIABLE) {
        Ok(text) => parse_now(&text)?,
        Err(_) => conversion_time(jiff::ZonedDateTime::now().datetime()),
    };
    Ok(RenderOptions {
        now: Some(now),
        ..RenderOptions::default()
    })
}

/// A `CWK_NOW` value: an ISO 8601 civil date-time, or a date alone (midnight).
pub fn parse_now(text: &str) -> Result<ConversionTime, String> {
    let parsed = text
        .parse::<DateTime>()
        .or_else(|_| {
            text.parse::<jiff::civil::Date>()
                .map(|date| date.to_datetime(jiff::civil::Time::midnight()))
        })
        .map_err(|e| format!("{NOW_VARIABLE}={text}: {e}"))?;
    Ok(conversion_time(parsed))
}

fn conversion_time(at: DateTime) -> ConversionTime {
    let byte = |v: i8| u8::try_from(v).unwrap_or(0);
    ConversionTime {
        year: i32::from(at.year()),
        month: byte(at.month()),
        day: byte(at.day()),
        hour: byte(at.hour()),
        minute: byte(at.minute()),
        second: byte(at.second()),
    }
}

#[cfg(test)]
mod tests {
    use super::parse_now;

    #[test]
    fn reads_a_date_time_or_a_date() {
        let at = parse_now("2026-07-03T09:05:07").unwrap();
        assert_eq!(
            (at.year, at.month, at.day, at.hour, at.minute, at.second),
            (2026, 7, 3, 9, 5, 7)
        );
        assert_eq!(parse_now("2026-12-29").unwrap().hour, 0);
        assert!(parse_now("yesterday").is_err());
    }
}
