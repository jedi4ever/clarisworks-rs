//! How far each glyph of a text segment moves beyond its natural advance so the segment
//! fills the width layout gave it (whole-point QuickDraw advances, ADR 0040), shared by the
//! writers so PDF, HTML and SVG text end at the same x (ADR 0049).
//!
//! The PDF writer adds the share to every glyph's advance, as the printer driver's `ashow`
//! spreads AppleWorks's runs; HTML writes it as `letter-spacing`, SVG as `textLength`.

use crate::fonts::{FontSet, NOTDEF};
use crate::model::TextSegment;
use std::sync::OnceLock;

/// The bundled fonts, parsed once for the writers that only need advances.
#[must_use]
pub fn shared_fonts() -> Option<&'static FontSet> {
    static FONTS: OnceLock<Option<FontSet>> = OnceLock::new();
    FONTS.get_or_init(FontSet::bundled).as_ref()
}

/// Points added after every glyph of `segment` (as drawn, after any horizontal squeeze):
/// the letter spacing plus an equal share of the difference between the laid-out width and
/// the glyphs' own advances in the bundled face. A segment without a width keeps its letter
/// spacing only.
#[must_use]
pub fn spread_per_glyph(segment: &TextSegment, fonts: &FontSet) -> f32 {
    let style = &segment.style;
    if segment.width <= 0.0 || !segment.width.is_finite() {
        return style.letter_spacing;
    }
    let face = fonts.face(style);
    let mut count = 0u32;
    let mut natural = 0.0;
    for ch in segment.text.chars() {
        natural += face.advance(face.glyph(ch).unwrap_or(NOTDEF));
        count += 1;
    }
    if count == 0 {
        return style.letter_spacing;
    }
    // A segment holds far fewer than 2^24 glyphs.
    #[allow(clippy::cast_precision_loss)]
    let count = count as f32;
    (segment.width - natural * style.size * style.width) / count
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::style::TextStyle;

    fn segment(text: &str, width: f32, style: TextStyle) -> TextSegment {
        TextSegment {
            x: 0.0,
            width,
            text: text.into(),
            style,
            inline: None,
            field: None,
        }
    }

    #[test]
    fn the_glyphs_plus_their_share_fill_the_laid_out_width() {
        let fonts = shared_fonts().expect("fonts");
        let style = TextStyle::default();
        let face = fonts.face(&style);
        let natural: f32 = "Hello".chars().map(|c| face.char_advance(c) * 12.0).sum();
        let share = spread_per_glyph(&segment("Hello", natural + 5.0, style), fonts);
        assert!((share - 1.0).abs() < 1e-4, "{share}");
    }

    #[test]
    fn squeezed_glyphs_are_measured_squeezed_and_widthless_segments_keep_their_spacing() {
        let fonts = shared_fonts().expect("fonts");
        let style = TextStyle {
            width: 0.5,
            letter_spacing: -1.0,
            ..TextStyle::default()
        };
        let face = fonts.face(&style);
        let natural = face.char_advance('m') * 12.0 * 0.5;
        let share = spread_per_glyph(&segment("m", natural + 2.0, style), fonts);
        assert!((share - 2.0).abs() < 1e-4, "{share}");
        assert!((spread_per_glyph(&segment("m", 0.0, style), fonts) + 1.0).abs() < 1e-6);
    }
}
