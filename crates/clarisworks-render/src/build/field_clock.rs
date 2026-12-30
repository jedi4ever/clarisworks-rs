//! Date and time fields (control bytes 0x04 and 0x05 in the text): the file stores no value,
//! ClarisWorks shows the current date and time. The renderer shows the moment of conversion
//! the caller passes in [`crate::RenderOptions::now`]; without one the fields stay empty, as in
//! plain text and libmwaw's text output (ADR 0024, `docs/format/text-tokens.md`).
//!
//! The moment is set for the length of one build with [`with_clock`] (a scoped
//! thread-local), so the text hooks deep in the layout can read it without a parameter on
//! every function between.

use std::cell::Cell;

/// A local calendar date and wall-clock time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConversionTime {
    /// Calendar year (e.g. 2026).
    pub year: i32,
    /// Month, 1 to 12.
    pub month: u8,
    /// Day of the month, 1 to 31.
    pub day: u8,
    /// Hour, 0 to 23.
    pub hour: u8,
    /// Minute, 0 to 59.
    pub minute: u8,
    /// Second, 0 to 59.
    pub second: u8,
}

/// The date-field control byte.
pub const DATE_FIELD: u8 = 0x04;
/// The time-field control byte.
pub const TIME_FIELD: u8 = 0x05;

thread_local! {
    static NOW: Cell<Option<ConversionTime>> = const { Cell::new(None) };
}

/// Restores the previous clock when a build ends, also by panic.
struct Restore(Option<ConversionTime>);

impl Drop for Restore {
    fn drop(&mut self) {
        NOW.with(|now| now.set(self.0));
    }
}

/// Runs `build` with `now` as the moment date and time fields show.
pub fn with_clock<T>(now: Option<ConversionTime>, build: impl FnOnce() -> T) -> T {
    let _restore = Restore(NOW.with(|cell| cell.replace(now)));
    build()
}

/// The text a date or time field byte shows in the current build; `None` for other bytes
/// or without a clock. The file stores no field format we can decode, so the date is written
/// as AppleWorks prints it on a US system by default, `m/d/yy` (ADR 0040: 56 of 79 private and
/// 31 of 47 public prints with a date field), and the time `HH:MM` (libmwaw's pattern).
#[must_use]
pub fn field_text(byte: u8) -> Option<String> {
    let now = NOW.with(Cell::get)?;
    match byte {
        DATE_FIELD => Some(format!(
            "{}/{}/{:02}",
            now.month,
            now.day,
            now.year.rem_euclid(100)
        )),
        TIME_FIELD => Some(format!("{:02}:{:02}", now.hour, now.minute)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::{field_text, with_clock, ConversionTime};

    const NEW_YEAR: ConversionTime = ConversionTime {
        year: 2027,
        month: 1,
        day: 1,
        hour: 0,
        minute: 30,
        second: 0,
    };

    #[test]
    fn fields_show_the_clock_only_inside_a_build() {
        assert_eq!(field_text(4), None);
        let inside = with_clock(Some(NEW_YEAR), || (field_text(4), field_text(5), field_text(6)));
        assert_eq!(inside, (Some("1/1/27".into()), Some("00:30".into()), None));
        assert_eq!(field_text(5), None);
    }

    #[test]
    fn a_panicking_build_still_restores_the_clock() {
        let result = std::panic::catch_unwind(|| with_clock(Some(NEW_YEAR), || panic!("boom")));
        assert!(result.is_err());
        assert_eq!(field_text(4), None);
    }
}
