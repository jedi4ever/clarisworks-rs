//! Which bundled family stands in for a Mac (or Windows) font name.
//!
//! Matching is by name keywords, so "Times New Roman", "Times-Roman" and "Times" all land
//! on the serif family. Unknown and decorative fonts fall back to serif, the family most
//! corpus text uses (libmwaw reports Times New Roman for 70 % of corpus spans).

use crate::style::FontFamily;

/// Name fragments (lower case, spaces removed) for the sans and mono families.
const SANS: &[&str] = &[
    "helvetica",
    "geneva",
    "chicago",
    "arial",
    "charcoal",
    "system",
    "mssansserif",
    "verdana",
    "lucida",
    "avantgarde",
    "gillsans",
    "futura",
    "optima",
    "univers",
    "tahoma",
    "trebuchet",
    "sans",
];
const MONO: &[&str] = &["courier", "monaco", "mono", "consolas", "typewriter"];
/// Name fragments of narrow and condensed designs.
const NARROW: &[&str] = &["narrow", "condensed", "compressed"];
/// Average advance of Arial Narrow against Arial (the narrow design is a horizontally
/// compressed Arial: 82 %; also used for other "narrow" and "condensed" names).
pub const NARROW_WIDTH: f32 = 0.82;

/// The horizontal scale that makes the bundled face as wide as font `name`.
#[must_use]
pub fn width_for_font_name(name: &str) -> f32 {
    let key = name.to_lowercase();
    if NARROW.iter().any(|n| key.contains(n)) {
        NARROW_WIDTH
    } else {
        1.0
    }
}

/// The family for a font name; serif when nothing matches.
#[must_use]
pub fn family_for_font_name(name: &str) -> FontFamily {
    let key: String = name
        .chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect();
    if MONO.iter().any(|m| key.contains(m)) {
        FontFamily::Mono
    } else if SANS.iter().any(|s| key.contains(s)) {
        FontFamily::Sans
    } else {
        FontFamily::Serif
    }
}

/// Name of a classic Mac font family number (Inside Macintosh: Text, Font Manager
/// family numbers). ClarisWorks 1–3 runs hold these numbers: the corpus files use 3, 16,
/// 20 and 21, and libmwaw names Geneva, Palatino, Times and Helvetica for the same files.
#[must_use]
pub fn classic_font_name(number: u16) -> Option<&'static str> {
    Some(match number {
        0 => "Chicago",
        1 | 3 => "Geneva",
        2 => "New York",
        4 => "Monaco",
        5 => "Venice",
        6 => "London",
        7 => "Athens",
        8 => "San Francisco",
        9 => "Toronto",
        11 => "Cairo",
        12 => "Los Angeles",
        16 => "Palatino",
        20 => "Times",
        21 => "Helvetica",
        22 => "Courier",
        23 => "Symbol",
        24 => "Mobile",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_mac_font_names_to_families() {
        for (name, family) in [
            ("Times", FontFamily::Serif),
            ("New York", FontFamily::Serif),
            ("Times New Roman", FontFamily::Serif),
            ("Palatino", FontFamily::Serif),
            ("Helvetica", FontFamily::Sans),
            ("Geneva", FontFamily::Sans),
            ("Chicago", FontFamily::Sans),
            ("MS Sans Serif", FontFamily::Sans),
            ("Courier", FontFamily::Mono),
            ("Monaco", FontFamily::Mono),
            ("Courier New", FontFamily::Mono),
            ("Dauphin", FontFamily::Serif),
            ("", FontFamily::Serif),
        ] {
            assert_eq!(family_for_font_name(name), family, "{name}");
        }
    }

    #[test]
    fn narrow_and_condensed_names_draw_narrower() {
        assert_eq!(width_for_font_name("Arial Narrow"), NARROW_WIDTH);
        assert_eq!(width_for_font_name("Helvetica Condensed"), NARROW_WIDTH);
        assert_eq!(width_for_font_name("Arial"), 1.0);
    }

    #[test]
    fn knows_classic_font_numbers() {
        assert_eq!(classic_font_name(20), Some("Times"));
        assert_eq!(classic_font_name(4), Some("Monaco"));
        assert_eq!(classic_font_name(3), Some("Geneva"));
        assert_eq!(classic_font_name(16), Some("Palatino"));
        assert_eq!(classic_font_name(999), None);
        let names: Vec<&str> = [0, 2, 5, 6, 7, 8, 9, 11, 12, 21, 22, 23, 24]
            .into_iter()
            .filter_map(classic_font_name)
            .collect();
        assert_eq!(
            names,
            [
                "Chicago",
                "New York",
                "Venice",
                "London",
                "Athens",
                "San Francisco",
                "Toronto",
                "Cairo",
                "Los Angeles",
                "Helvetica",
                "Courier",
                "Symbol",
                "Mobile"
            ]
        );
        assert_eq!(classic_font_name(10), None);
    }
}
