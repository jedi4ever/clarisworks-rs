//! One parsed font: character to glyph, advances and vertical metrics (via `skrifa`).

use skrifa::instance::{LocationRef, Size};
use skrifa::{FontRef, GlyphId, MetadataProvider};

/// Metrics of one bundled font, normalised to the em (multiply by the point size).
pub struct FontFace {
    font: FontRef<'static>,
    units_per_em: f32,
    /// Ascent above the baseline, in ems.
    pub ascent: f32,
    /// Descent below the baseline (positive), in ems.
    pub descent: f32,
    /// Line gap, in ems.
    pub leading: f32,
}

/// Glyph 0 (`.notdef`, drawn as a box) stands in for characters the font lacks.
pub const NOTDEF: u16 = 0;

/// The letter a letterlike or number-form math character is drawn as when the font has no
/// glyph for it (their Unicode compatibility forms): the bundled Liberation fonts lack ℝ.
fn plain_letter(ch: char) -> Option<char> {
    Some(match ch {
        'ℂ' => 'C',
        'ℕ' => 'N',
        'ℝ' => 'R',
        'ℤ' => 'Z',
        'ℯ' => 'e',
        'ℎ' => 'h',
        'Ⅰ' => 'I',
        'Ⅾ' => 'D',
        'ⅴ' => 'v',
        _ => return None,
    })
}

impl FontFace {
    /// Parses `data`; `None` when it is not a usable font.
    #[must_use]
    pub fn new(data: &'static [u8]) -> Option<FontFace> {
        let font = FontRef::new(data).ok()?;
        let metrics = font.metrics(Size::unscaled(), LocationRef::default());
        let units_per_em = f32::from(metrics.units_per_em);
        if units_per_em <= 0.0 {
            return None;
        }
        Some(FontFace {
            font,
            units_per_em,
            ascent: metrics.ascent / units_per_em,
            descent: -metrics.descent / units_per_em,
            leading: metrics.leading / units_per_em,
        })
    }

    /// The glyph for `ch`, if the font has one; for a letterlike math letter the font lacks
    /// (ℝ, ℕ, ℤ, ℂ… from the Math font, `clarisworks` `math_charset`), the plain letter's.
    #[must_use]
    pub fn glyph(&self, ch: char) -> Option<u16> {
        self.mapped(ch)
            .or_else(|| plain_letter(ch).and_then(|plain| self.mapped(plain)))
    }

    /// The font's own glyph for `ch`, without the math-letter fallback.
    fn mapped(&self, ch: char) -> Option<u16> {
        let glyph = self.font.charmap().map(ch)?;
        u16::try_from(glyph.to_u32()).ok().filter(|&g| g != NOTDEF)
    }

    /// Advance width of a glyph, in ems.
    #[must_use]
    pub fn advance(&self, glyph: u16) -> f32 {
        let metrics = self.font.glyph_metrics(Size::unscaled(), LocationRef::default());
        metrics
            .advance_width(GlyphId::new(u32::from(glyph)))
            .unwrap_or(0.0)
            / self.units_per_em
    }

    /// Advance of `ch` in ems, using the replacement glyph when the font lacks it.
    #[must_use]
    pub fn char_advance(&self, ch: char) -> f32 {
        self.advance(self.glyph(ch).unwrap_or(NOTDEF))
    }
}

#[cfg(test)]
mod tests {
    use super::FontFace;
    use crate::fonts::bundled::BUNDLED_FONTS;

    #[test]
    fn every_bundled_font_parses_and_covers_mac_roman() {
        let mac_roman: String = (0x20u8..=0xff)
            .map(|b| clarisworks::Encoding::MacRoman.decode(&[b]))
            .collect();
        for font in &BUNDLED_FONTS {
            let face = FontFace::new(font.data).expect("bundled font parses");
            assert!(face.ascent > 0.5 && face.descent > 0.1, "metrics");
            // The Apple logo (U+F8FF, Mac Roman 0xF0) is in no free font.
            let missing: Vec<char> = mac_roman
                .chars()
                .filter(|&c| c != '\u{7f}' && c != '\u{f8ff}' && face.glyph(c).is_none())
                .collect();
            assert!(missing.is_empty(), "missing {missing:?}");
        }
    }

    #[test]
    fn mono_advances_are_equal_and_missing_glyphs_have_width() {
        let mono = FontFace::new(BUNDLED_FONTS[8].data).unwrap();
        assert!((mono.char_advance('i') - mono.char_advance('W')).abs() < 1e-6);
        assert!((mono.char_advance('i') - 0.6).abs() < 0.01);
        assert!(mono.glyph('\u{65e5}').is_none());
        assert!(mono.char_advance('\u{65e5}') > 0.0);
    }

    #[test]
    fn double_struck_and_letterlike_math_letters_fall_back_to_the_plain_letter() {
        for font in &BUNDLED_FONTS {
            let face = FontFace::new(font.data).unwrap();
            for (math, plain) in [
                ('ℝ', 'R'),
                ('ℕ', 'N'),
                ('ℤ', 'Z'),
                ('ℂ', 'C'),
                ('ℯ', 'e'),
                ('ℎ', 'h'),
                ('Ⅰ', 'I'),
                ('Ⅾ', 'D'),
                ('ⅴ', 'v'),
            ] {
                let glyph = face.glyph(math);
                assert!(glyph.is_some(), "{math}");
                assert!(
                    face.mapped(math).is_some() || glyph == face.glyph(plain),
                    "{math}"
                );
            }
        }
    }
}
