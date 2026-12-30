//! The classic families' `GetFontInfo` rules.
//!
//! QuickDraw's `GetFontInfo` gives a font's ascent, descent and leading in whole points
//! (Inside Macintosh: Text, "Font Manager"); a line advances by their sum. The values for the
//! built-in families are the Mac OS 9.0 measurements published with the `systemless` project
//! (`docs/specs/pdf-rendering.md`, ADR 0023): one rule per family and field, with exceptions
//! at 9 and 10 points where the bitmap strikes differ.

use super::MacFont;

/// [ascent, descent, leading] of a classic family at `size` (1 to 2000) points.
pub(super) fn metrics(font: MacFont, size: i32) -> [i32; 3] {
    strike_exception(font, size).unwrap_or_else(|| rule(font, size))
}

/// The sizes whose bitmap strikes break the family rule.
fn strike_exception(font: MacFont, size: i32) -> Option<[i32; 3]> {
    use MacFont::{Courier, Geneva, Helvetica, Monaco, NewYork, Palatino, Symbol, Times};
    Some(match (font, size) {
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
fn rule(font: MacFont, size: i32) -> [i32; 3] {
    match font {
        // Bitmap-style designs: ascent = size, descent a quarter, leading a twelfth.
        MacFont::Chicago | MacFont::NewYork | MacFont::Geneva | MacFont::Monaco => {
            [size, ratio_half_down(size, 1, 4), ratio_half_up(size, 1, 12)]
        }
        MacFont::Palatino => [ratio_half_up(size, 51, 62), ratio_half_down(size, 5, 18), 0],
        MacFont::Helvetica => below_rest(size, ratio_half_up(size, 10, 13)),
        MacFont::Symbol => below_rest(size, ratio_half_up(size, 7, 10)),
        // Times and Courier; the TrueType families never get here (`MacFont::line_metrics`).
        _ => below_rest(size, ratio_half_up(size, 3, 4)),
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
