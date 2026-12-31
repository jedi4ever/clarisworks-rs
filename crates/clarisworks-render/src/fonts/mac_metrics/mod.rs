//! The Mac fonts whose QuickDraw metrics are known, so text lays out as it did in AppleWorks.
//!
//! The bundled Liberation faces draw the text, but the Mac's own fonts measure differently:
//! their lines are shorter (Times 12: 12 points a line against Liberation's 13.8) and, with
//! fractional widths off, each glyph advances by the Mac's hinted whole-point width, which
//! from 11 points on differs from the rounded outline width for some glyphs. Two sources:
//!
//! - the classic families' `GetFontInfo` rules (`classic.rs`, ADR 0023): ascent, descent and
//!   leading at any size;
//! - glyph advances and line heights measured on AppleWorks's own prints of synthetic
//!   documents in the emulator (`measured.rs`, ADR 0046), per font, size and style.

mod classic;
mod measured;

pub use measured::{measured_face, MeasuredFace};

use crate::layout::LineMetrics;

/// A Mac font family whose QuickDraw metrics are known (by rule or measured).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MacFont {
    /// Chicago (the classic system font).
    Chicago,
    /// New York.
    NewYork,
    /// Geneva.
    Geneva,
    /// Monaco.
    Monaco,
    /// Palatino.
    Palatino,
    /// Times.
    Times,
    /// Helvetica.
    Helvetica,
    /// Courier.
    Courier,
    /// Symbol.
    Symbol,
    /// Times New Roman (TrueType: measured only).
    TimesNewRoman,
    /// Arial (TrueType: measured only).
    Arial,
    /// Courier New (TrueType: measured only).
    CourierNew,
    /// Georgia (TrueType: measured only).
    Georgia,
    /// Verdana (TrueType: measured only).
    Verdana,
    /// Trebuchet MS (TrueType: measured only).
    TrebuchetMs,
    /// Comic Sans MS (TrueType: measured only).
    ComicSansMs,
    /// A font the Mac does not have, which QuickDraw lays out in the application font: Geneva's
    /// line rule and Geneva's advances measured on AppleWorks's prints (table name "Missing
    /// Geneva", kept apart from Geneva's own runs, ADR 0046; ClarisWorks 1–3 files, ADR 0074).
    MissingGeneva,
}

impl MacFont {
    /// The family a font name stands for: the exact Mac family name (case and spaces
    /// ignored), so "Arial Narrow" or "Helvetica Neue" are none of these.
    #[must_use]
    pub fn from_name(name: &str) -> Option<MacFont> {
        let key: String = name
            .chars()
            .filter(|c| c.is_alphanumeric())
            .flat_map(char::to_lowercase)
            .collect();
        Some(match key.as_str() {
            "chicago" => MacFont::Chicago,
            "newyork" => MacFont::NewYork,
            "geneva" => MacFont::Geneva,
            "monaco" => MacFont::Monaco,
            "palatino" => MacFont::Palatino,
            "times" => MacFont::Times,
            "helvetica" => MacFont::Helvetica,
            "courier" => MacFont::Courier,
            "symbol" => MacFont::Symbol,
            "timesnewroman" => MacFont::TimesNewRoman,
            "arial" => MacFont::Arial,
            "couriernew" => MacFont::CourierNew,
            "georgia" => MacFont::Georgia,
            "verdana" => MacFont::Verdana,
            "trebuchetms" => MacFont::TrebuchetMs,
            "comicsansms" => MacFont::ComicSansMs,
            "missinggeneva" => MacFont::MissingGeneva,
            _ => return None,
        })
    }

    /// Whether this is one of the classic bitmap-era families with a `GetFontInfo` rule.
    #[must_use]
    pub fn is_classic(self) -> bool {
        use MacFont::{
            Chicago, Courier, Geneva, Helvetica, MissingGeneva, Monaco, NewYork, Palatino, Symbol, Times,
        };
        matches!(
            self,
            Chicago
                | NewYork
                | Geneva
                | Monaco
                | Palatino
                | Times
                | Helvetica
                | Courier
                | Symbol
                | MissingGeneva
        )
    }

    /// Ascent, descent and leading in whole points at `size` points (0 means 12) by the
    /// classic family rule; `None` for the TrueType families, whose face metrics or measured
    /// line heights apply.
    #[must_use]
    pub fn line_metrics(self, size: u16) -> Option<LineMetrics> {
        if !self.is_classic() {
            return None;
        }
        let size = if size == 0 { 12 } else { i32::from(size.min(2000)) };
        let family = if self == MacFont::MissingGeneva {
            MacFont::Geneva
        } else {
            self
        };
        let [ascent, descent, leading] = classic::metrics(family, size);
        #[allow(clippy::cast_precision_loss)] // small whole numbers
        Some(LineMetrics {
            ascent: ascent as f32,
            descent: descent as f32,
            leading: leading as f32,
        })
    }
}

#[cfg(test)]
#[path = "mod_test.rs"]
mod tests;
