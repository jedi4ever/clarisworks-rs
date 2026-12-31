//! Fonts the Mac does not have, in ClarisWorks 1–3 files (runs name fonts by Mac font number).
//!
//! AppleWorks 6 lays text in a font it cannot find out in the application font, Geneva, and
//! the `LaserWriter` driver prints Geneva as Helvetica (ADR 0074). Public `DANSE.CWK` (ClarisWorks 1, made
//! on Windows): every run is in MS Sans Serif, Dauphin, Hancock or `ShelleyAllegro BT`;
//! AppleWorks's print has only Helvetica, at 1.04 times each run's size, and Geneva's line
//! steps (14 points: 18), so its lines wrap and its pages fill as Geneva's do. AppleWorks 6
//! files name their fonts, and AppleWorks substitutes those otherwise (private Arial Narrow
//! documents print in Helvetica with Helvetica's lines; ADR 0070), so this is for generations
//! 1–3 only.

use crate::fonts::MacFont;
use clarisworks::{Document, Generation};

/// Font names (letters and digits, lower case) a Mac OS 9 system with AppleWorks 6 and the
/// `LaserWriter 8` driver has: the classic families, the system's TrueType fonts and the
/// printer's own families.
const INSTALLED: &[&str] = &[
    "chicago",
    "charcoal",
    "geneva",
    "monaco",
    "newyork",
    "palatino",
    "times",
    "helvetica",
    "courier",
    "symbol",
    "venice",
    "london",
    "athens",
    "sanfrancisco",
    "toronto",
    "cairo",
    "losangeles",
    "mobile",
    "capitals",
    "gadget",
    "sand",
    "techno",
    "textile",
    "hoeflertext",
    "applechancery",
    "skia",
    "zapfdingbats",
    "arial",
    "arialblack",
    "timesnewroman",
    "couriernew",
    "georgia",
    "verdana",
    "trebuchetms",
    "comicsansms",
    "impact",
    "webdings",
    "andalemono",
    "avantgarde",
    "bookman",
    "helveticanarrow",
    "newcenturyschlbk",
    "newcenturyschoolbook",
    "zapfchancery",
    "lucidagrande",
];

/// The Mac font AppleWorks lays a run in font `name` out with when the Mac lacks it: Geneva
/// (its rule and measured advances, `MacFont::MissingGeneva`) in a ClarisWorks 1–3 file;
/// `None` otherwise (the font itself, or not known).
#[must_use]
pub fn stand_in(doc: &Document, name: &str) -> Option<MacFont> {
    let old = matches!(
        doc.generation(),
        Generation::ClarisWorks1 | Generation::ClarisWorks2To3
    );
    (old && !installed(name)).then_some(MacFont::MissingGeneva)
}

/// Whether a Mac with AppleWorks 6 has font `name`.
fn installed(name: &str) -> bool {
    let key: String = name
        .chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect();
    key.is_empty() || INSTALLED.contains(&key.as_str())
}

#[cfg(test)]
mod tests {
    use super::installed;

    #[test]
    fn mac_fonts_are_installed_and_windows_fonts_are_not() {
        for name in ["Geneva", "Times New Roman", "New York", "Zapf Chancery", ""] {
            assert!(installed(name), "{name}");
        }
        for name in [
            "MS Sans Serif",
            "Dauphin",
            "Hancock",
            "ShelleyAllegro BT",
            "Arial Narrow",
        ] {
            assert!(!installed(name), "{name}");
        }
    }
}
