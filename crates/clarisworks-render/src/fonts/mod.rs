//! Fonts: the bundled Liberation families, name mapping, and measuring with them.

mod advance;
mod bundled;
mod face;
mod family_map;
mod mac_metrics;

pub use advance::whole_point_advance;
pub use bundled::{font_index, BundledFont, BUNDLED_FONTS};
pub use face::{FontFace, NOTDEF};
pub use family_map::{classic_font_name, family_for_font_name, width_for_font_name, NARROW_WIDTH};
pub use mac_metrics::MacFont;

use crate::layout::{LineMetrics, TextMeasure};
use crate::style::TextStyle;

/// All bundled faces, parsed once; measures text for layout.
pub struct FontSet {
    faces: Vec<FontFace>,
}

impl FontSet {
    /// Parses the bundled fonts. `None` only if a bundled file is damaged (tested).
    #[must_use]
    pub fn bundled() -> Option<FontSet> {
        let faces = BUNDLED_FONTS
            .iter()
            .map(|font| FontFace::new(font.data))
            .collect::<Option<Vec<_>>>()?;
        Some(FontSet { faces })
    }

    /// The face that draws `style`.
    #[must_use]
    pub fn face(&self, style: &TextStyle) -> &FontFace {
        &self.faces[font_index(style.family, style.bold, style.italic)]
    }
}

impl TextMeasure for FontSet {
    fn advance(&self, style: &TextStyle, ch: char) -> f32 {
        // QuickDraw lays text out in whole points per glyph (ADR 0040); narrow faces are
        // their own fonts on the Mac, so their squeezed width is what is rounded.
        let natural = self.face(style).char_advance(ch) * style.size * style.width;
        whole_point_advance(natural) + style.letter_spacing
    }

    fn metrics(&self, style: &TextStyle) -> LineMetrics {
        if let Some(font) = style.mac_font {
            return font.line_metrics(whole_points(style.size));
        }
        // QuickDraw reports a TrueType font's ascent, descent and leading in whole points
        // too: the face's own metrics, each rounded (ADR 0023).
        let face = self.face(style);
        LineMetrics {
            ascent: (face.ascent * style.size).round(),
            descent: (face.descent * style.size).round(),
            leading: (face.leading * style.size).round(),
        }
    }
}

/// A point size as QuickDraw takes it: whole points, at least 1.
fn whole_points(size: f32) -> u16 {
    // Clamped to the u16 range first, so the cast cannot truncate.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let points = size.round().clamp(1.0, 2000.0) as u16;
    points
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::style::FontFamily;

    #[test]
    fn measures_with_the_styled_face() {
        let fonts = FontSet::bundled().unwrap();
        let regular = TextStyle::default();
        let bold = TextStyle {
            bold: true,
            ..regular
        };
        let mono = TextStyle {
            family: FontFamily::Mono,
            size: 10.0,
            ..regular
        };
        assert!(fonts.advance(&bold, 'm') > fonts.advance(&regular, 'm'));
        assert!((fonts.advance(&mono, 'x') - 6.0).abs() < 0.05);
        let narrow = TextStyle { width: 0.5, ..mono };
        assert!((fonts.advance(&narrow, 'x') - 3.0).abs() < 0.05);
        // Whole points: Liberation Serif's 'e' is 0.444 em, 5.33 points at 12.
        assert_eq!(fonts.advance(&regular, 'e'), 5.0);
        let line = fonts.metrics(&regular);
        assert!(line.ascent + line.descent > 12.0 && line.ascent + line.descent < 16.0);
        // Whole points, like QuickDraw's FontInfo: Liberation Serif (Times New Roman's
        // metrics) at 12 points is 11 + 3 + 1.
        assert_eq!((line.ascent, line.descent, line.leading), (11.0, 3.0, 1.0));
    }

    #[test]
    fn classic_mac_fonts_set_the_line_metrics() {
        let fonts = FontSet::bundled().unwrap();
        let times = TextStyle {
            mac_font: Some(MacFont::Times),
            ..TextStyle::default()
        };
        let line = fonts.metrics(&times);
        assert_eq!((line.ascent, line.descent, line.leading), (9.0, 3.0, 0.0));
        let geneva = TextStyle {
            mac_font: Some(MacFont::Geneva),
            size: 9.4,
            ..times
        };
        assert_eq!(fonts.metrics(&geneva).ascent, 10.0, "Geneva 9");
    }
}
