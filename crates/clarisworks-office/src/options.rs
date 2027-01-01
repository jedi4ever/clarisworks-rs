//! Export options: the text encoding and the conversion moment.

use clarisworks::{Document, Encoding};
use clarisworks_render::ConversionTime;

/// Options of the Word and Excel exports. The defaults: the detected encoding and no
/// conversion moment (date fields empty, no creation date in DOCX, 1980-01-01 in XLSX), so
/// the output is reproducible. Build with `OfficeOptions::default().encoding(..).now(..)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub struct OfficeOptions {
    /// The text encoding; `None` detects it ([`Document::encoding`]).
    pub encoding: Option<Encoding>,
    /// The moment date and time fields show and the files record as their creation time.
    pub now: Option<ConversionTime>,
}

impl OfficeOptions {
    /// These options decoding text with `encoding`.
    #[must_use]
    pub fn encoding(mut self, encoding: Encoding) -> Self {
        self.encoding = Some(encoding);
        self
    }

    /// These options with date fields and the creation time at `now`.
    #[must_use]
    pub fn now(mut self, now: ConversionTime) -> Self {
        self.now = Some(now);
        self
    }

    /// The encoding to use for `doc`.
    #[must_use]
    pub fn encoding_for(&self, doc: &Document) -> Encoding {
        self.encoding.unwrap_or_else(|| doc.encoding())
    }

    /// `now` as an ISO 8601 UTC stamp (`2026-07-03T09:05:00Z`), the conversion moment taken
    /// as UTC since ClarisWorks stores no time zone.
    #[must_use]
    pub fn stamp(&self) -> Option<String> {
        self.now.map(|t| {
            format!(
                "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z",
                t.year, t.month, t.day, t.hour, t.minute, t.second
            )
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builder_sets_encoding_and_moment() {
        let now = ConversionTime {
            year: 2026,
            month: 7,
            day: 3,
            hour: 9,
            minute: 5,
            second: 0,
        };
        let options = OfficeOptions::default().encoding(Encoding::MacRoman).now(now);
        assert_eq!(options.encoding, Some(Encoding::MacRoman));
        assert_eq!(options.stamp().as_deref(), Some("2026-07-03T09:05:00Z"));
        assert_eq!(OfficeOptions::default().stamp(), None);
    }
}
