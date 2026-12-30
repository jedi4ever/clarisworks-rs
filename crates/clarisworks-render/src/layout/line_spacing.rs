//! How a paragraph's line spacing turns a line's natural height into its printed one, as
//! AppleWorks 6 prints it (ADR 0057, measured with synthetic documents in the emulator).

use crate::style::ParagraphFormat;

/// The line's height above and below the baseline under the paragraph's spacing, from its
/// natural `ascent` and `below` (descent plus leading of the tallest run).
///
/// - Proportional (`n` lines, stored in half lines): the line keeps its ascent and gets
///   `(n - 1) × ascent` more below the baseline, cut to whole points, on every line including
///   the paragraph's last. Arial 12 (ascent 11, line 14) at 1.5 lines advances 19, not 21.
/// - Fixed points: exactly that height, whatever the fonts, three quarters of it (cut to whole
///   points) above the baseline.
#[must_use]
pub fn spaced_line(ascent: f32, below: f32, format: &ParagraphFormat) -> (f32, f32) {
    match format.line_height {
        Some(height) if height > 0.0 => {
            let above = whole_points(height * 0.75);
            (above, height - above)
        }
        _ => {
            let extra = whole_points((format.line_spacing - 1.0).max(0.0) * ascent);
            (ascent, below + extra)
        }
    }
}

/// Cut to whole points; a hair of tolerance keeps exact products (`1.5 × 12`) whole.
fn whole_points(value: f32) -> f32 {
    (value + 1e-3).floor()
}

#[cfg(test)]
#[path = "line_spacing_test.rs"]
mod tests;
