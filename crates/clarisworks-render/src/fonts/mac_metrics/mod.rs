//! Line metrics of the classic Mac fonts, so lines advance as they did in AppleWorks.
//!
//! The bundled Liberation faces draw the text, but their lines are taller than the Mac
//! fonts' (Times 12: 13.8 points against 12). QuickDraw's `GetFontInfo` gives a font's
//! ascent, descent and leading in whole points (Inside Macintosh: Text, "Font Manager");
//! a line advances by their sum. The values for the built-in families below are the
//! Mac OS 9.0 measurements published with the `systemless` project
//! (`docs/specs/pdf-rendering.md`, ADR 0023): one rule per family and field, with
//! exceptions at 9 and 10 points where the bitmap strikes differ.

use crate::layout::LineMetrics;

/// A classic Mac font family whose `GetFontInfo` metrics are known.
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
}

impl MacFont {
    /// The family a font name stands for: the exact Mac family name (case and spaces
    /// ignored). "Times New Roman", "Arial" and other TrueType names are not classic fonts.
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
            _ => return None,
        })
    }

    /// Ascent, descent and leading in whole points at `size` points (0 means 12).
    #[must_use]
    pub fn line_metrics(self, size: u16) -> LineMetrics {
        let size = if size == 0 { 12 } else { i32::from(size.min(2000)) };
        let [ascent, descent, leading] = self.strike_exception(size).unwrap_or_else(|| self.rule(size));
        #[allow(clippy::cast_precision_loss)] // small whole numbers
        LineMetrics {
            ascent: ascent as f32,
            descent: descent as f32,
            leading: leading as f32,
        }
    }

    /// The sizes whose bitmap strikes break the family rule.
    fn strike_exception(self, size: i32) -> Option<[i32; 3]> {
        use MacFont::{Courier, Geneva, Helvetica, Monaco, NewYork, Palatino, Symbol, Times};
        Some(match (self, size) {
            (NewYork | Geneva, 9) | (NewYork, 10) => [10, 2, 0],
            (Geneva, 10) => [10, 2, 1],
            (Monaco, 9) | (Symbol, 10) => [9, 2, 0],
            (Palatino, 10) => [9, 3, 0],
            (Times | Helvetica | Courier, 9) => [8, 2, 1],
            (Times | Helvetica | Courier, 10) => [9, 2, 1],
            (Symbol, 9) => [10, 3, 0],
            _ => return None,
        })
    }

    /// The family rule: [ascent, descent, leading].
    fn rule(self, size: i32) -> [i32; 3] {
        match self {
            // Bitmap-style designs: ascent = size, descent a quarter, leading a twelfth.
            MacFont::Chicago | MacFont::NewYork | MacFont::Geneva | MacFont::Monaco => {
                [size, ratio_half_down(size, 1, 4), ratio_half_up(size, 1, 12)]
            }
            MacFont::Palatino => [ratio_half_up(size, 51, 62), ratio_half_down(size, 5, 18), 0],
            MacFont::Times | MacFont::Courier => below_rest(size, ratio_half_up(size, 3, 4)),
            MacFont::Helvetica => below_rest(size, ratio_half_up(size, 10, 13)),
            MacFont::Symbol => below_rest(size, ratio_half_up(size, 7, 10)),
        }
    }
}

/// Outline-style designs: the descent is what the ascent leaves of the size, no leading.
fn below_rest(size: i32, ascent: i32) -> [i32; 3] {
    [ascent, size - ascent, 0]
}

/// `size × num / den`, halves rounded up.
fn ratio_half_up(size: i32, num: i32, den: i32) -> i32 {
    (2 * size * num + den).div_euclid(2 * den)
}

/// `size × num / den`, halves rounded down.
fn ratio_half_down(size: i32, num: i32, den: i32) -> i32 {
    (2 * size * num + den - 1).div_euclid(2 * den)
}

#[cfg(test)]
#[path = "mac_metrics_test.rs"]
mod tests;
