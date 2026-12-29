//! Fonts: the bundled Liberation families, name mapping, and measuring with them.

mod bundled;
mod face;
mod family_map;

pub use bundled::{font_index, BundledFont, BUNDLED_FONTS};
pub use face::{FontFace, NOTDEF};
pub use family_map::{classic_font_name, family_for_font_name, width_for_font_name, NARROW_WIDTH};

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
        self.face(style).char_advance(ch) * style.size * style.width
    }

    fn metrics(&self, style: &TextStyle) -> LineMetrics {
        let face = self.face(style);
        LineMetrics {
            ascent: face.ascent * style.size,
            descent: face.descent * style.size,
            leading: face.leading * style.size,
        }
    }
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
        let line = fonts.metrics(&regular);
        assert!(line.ascent + line.descent > 12.0 && line.ascent + line.descent < 16.0);
    }
}
