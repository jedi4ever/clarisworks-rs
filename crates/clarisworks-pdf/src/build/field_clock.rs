//! Date and time fields (control bytes 0x04 and 0x05 in the text): the file stores no value,
//! ClarisWorks shows the current date and time. The renderer shows the moment of conversion
//! the caller passes in [`RenderOptions::now`]; without one the fields stay empty, as in
//! plain text and libmwaw's text output (ADR 0024, `docs/format/text-tokens.md`).
//!
//! The moment is set for the length of one build with [`with_clock`] (a scoped
//! thread-local), so the text hooks deep in the layout can read it without a parameter on
//! every function between.

use std::cell::Cell;

/// A local calendar date and wall-clock time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConversionTime {
    pub year: i32,
    pub month: u8,
    pub day: u8,
    pub hour: u8,
    pub minute: u8,
    pub second: u8,
}

/// Rendering choices beyond the document and the encoding.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RenderOptions {
    /// What date and time fields show; `None` leaves them empty.
    pub now: Option<ConversionTime>,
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
/// or without a clock. The file stores no field format (libmwaw sends a date field without
/// one and a time as `%H:%M`), so the date is written `d-m-yyyy` and the time `HH:MM`.
#[must_use]
pub fn field_text(byte: u8) -> Option<String> {
    let now = NOW.with(Cell::get)?;
    match byte {
        DATE_FIELD => Some(format!("{}-{}-{:04}", now.day, now.month, now.year)),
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
        assert_eq!(inside, (Some("1-1-2027".into()), Some("00:30".into()), None));
        assert_eq!(field_text(5), None);
    }

    #[test]
    fn a_panicking_build_still_restores_the_clock() {
        let result = std::panic::catch_unwind(|| with_clock(Some(NEW_YEAR), || panic!("boom")));
        assert!(result.is_err());
        assert_eq!(field_text(4), None);
    }
}
