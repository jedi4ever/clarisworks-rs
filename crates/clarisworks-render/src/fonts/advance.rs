//! Glyph advances as QuickDraw lays text out: whole points.
//!
//! With fractional widths off (AppleWorks's default), QuickDraw advances the pen by each
//! glyph's width rounded to a whole point at the font's size, and the printer driver prints
//! each run with `ashow` spacing that stretches the printer font to that width
//! (`docs/format/text-measure.md`, ADR 0040). Measured on AppleWorks's own prints, the
//! rounded Liberation widths give the run width exactly for 95 to 100 % of the runs at 6 to 10
//! points (Arial, Times New Roman); above that the Mac's hinted widths differ by a point
//! here and there, and the rounded widths are still closer than the unrounded ones.

/// The advance QuickDraw gives a glyph whose unrounded width is `natural` points: the
/// nearest whole point, halves up. Widths under a point (combining marks, zero-width
/// characters) keep their value.
#[must_use]
pub fn whole_point_advance(natural: f32) -> f32 {
    if natural < 1.0 {
        natural
    } else {
        (natural + 0.5).floor()
    }
}

#[cfg(test)]
mod tests {
    use super::whole_point_advance;

    #[test]
    fn rounds_to_whole_points_halves_up() {
        // Arial 9: 'c' is 0.5 em = 4.5 points, which AppleWorks advances by 5.
        assert_eq!(whole_point_advance(4.5), 5.0);
        assert_eq!(whole_point_advance(3.334), 3.0);
        assert_eq!(whole_point_advance(7.337), 7.0);
        assert_eq!(whole_point_advance(0.0), 0.0);
        assert_eq!(whole_point_advance(0.4), 0.4);
    }
}
