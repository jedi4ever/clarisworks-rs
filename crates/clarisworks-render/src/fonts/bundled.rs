//! The bundled Liberation fonts (SIL OFL 1.1, `fonts/LICENSE-OFL-1.1.txt`), unmodified.

use crate::style::FontFamily;

/// One bundled font file and the style it covers.
pub struct BundledFont {
    /// The family this file draws.
    pub family: FontFamily,
    /// Whether this file is the bold face.
    pub bold: bool,
    /// Whether this file is the italic face.
    pub italic: bool,
    /// The TrueType file's bytes.
    pub data: &'static [u8],
}

macro_rules! font {
    ($family:ident, $bold:expr, $italic:expr, $file:literal) => {
        BundledFont {
            family: FontFamily::$family,
            bold: $bold,
            italic: $italic,
            data: include_bytes!(concat!("../../fonts/", $file)),
        }
    };
}

/// Every bundled font: three families, four styles each.
pub static BUNDLED_FONTS: [BundledFont; 12] = [
    font!(Serif, false, false, "LiberationSerif-Regular.ttf"),
    font!(Serif, true, false, "LiberationSerif-Bold.ttf"),
    font!(Serif, false, true, "LiberationSerif-Italic.ttf"),
    font!(Serif, true, true, "LiberationSerif-BoldItalic.ttf"),
    font!(Sans, false, false, "LiberationSans-Regular.ttf"),
    font!(Sans, true, false, "LiberationSans-Bold.ttf"),
    font!(Sans, false, true, "LiberationSans-Italic.ttf"),
    font!(Sans, true, true, "LiberationSans-BoldItalic.ttf"),
    font!(Mono, false, false, "LiberationMono-Regular.ttf"),
    font!(Mono, true, false, "LiberationMono-Bold.ttf"),
    font!(Mono, false, true, "LiberationMono-Italic.ttf"),
    font!(Mono, true, true, "LiberationMono-BoldItalic.ttf"),
];

/// Index into [`BUNDLED_FONTS`] for a family and style.
#[must_use]
pub fn font_index(family: FontFamily, bold: bool, italic: bool) -> usize {
    let base = match family {
        FontFamily::Serif => 0,
        FontFamily::Sans => 4,
        FontFamily::Mono => 8,
    };
    base + usize::from(bold) + 2 * usize::from(italic)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn index_matches_the_table() {
        for family in [FontFamily::Serif, FontFamily::Sans, FontFamily::Mono] {
            for bold in [false, true] {
                for italic in [false, true] {
                    let font = &BUNDLED_FONTS[font_index(family, bold, italic)];
                    assert_eq!((font.family, font.bold, font.italic), (family, bold, italic));
                }
            }
        }
    }
}
