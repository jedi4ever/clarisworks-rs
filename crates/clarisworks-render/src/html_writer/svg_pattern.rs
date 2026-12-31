//! Two-colour patterns as SVG `<pattern>` definitions (8×8 user units, the first tile at the
//! shape's corner, `ShapeItem::pattern_origin`), and shape rotation as a `transform`
//! attribute. Ids derive from the content and origin, so equal patterns share one.

use super::escape::num;
use super::text::hex_color;
use crate::model::{PatternFill, Rotation, PATTERN_TILE};
use std::collections::hash_map::DefaultHasher;
use std::fmt::Write;
use std::hash::{Hash, Hasher};

/// `(id, <defs>…</defs>)` for one pattern.
#[must_use]
pub fn pattern_definition(pattern: &PatternFill, origin: (f32, f32)) -> (String, String) {
    let mut hasher = DefaultHasher::new();
    pattern.hash(&mut hasher);
    (origin.0.to_bits(), origin.1.to_bits()).hash(&mut hasher);
    let id = format!("p{:016x}", hasher.finish());
    let mut pixels = String::new();
    for (x, y, width) in pattern.foreground_runs() {
        let _ = write!(pixels, "M{x} {y}h{width}v1h-{width}z");
    }
    let tile = num(PATTERN_TILE);
    let defs = format!(
        "<defs><pattern id=\"{id}\" patternUnits=\"userSpaceOnUse\" x=\"{}\" y=\"{}\" width=\"{tile}\" height=\"{tile}\">\
         <rect width=\"{tile}\" height=\"{tile}\" fill=\"{}\"/><path d=\"{pixels}\" fill=\"{}\"/>\
         </pattern></defs>",
        num(origin.0),
        num(origin.1),
        hex_color(pattern.background),
        hex_color(pattern.foreground)
    );
    (id, defs)
}

/// ` transform="rotate(…)"` for a rotated shape (SVG turns clockwise for positive angles
/// on its y-down canvas, AppleWorks counter-clockwise), empty without a rotation.
#[must_use]
pub fn rotation_attribute(rotation: Option<&Rotation>) -> String {
    rotation.map_or_else(String::new, |turn| {
        format!(
            " transform=\"rotate({} {} {})\"",
            num(-turn.degrees),
            num(turn.centre.0),
            num(turn.centre.1)
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::style::Rgb;

    #[test]
    fn a_pattern_is_a_tile_of_its_foreground_runs_on_its_background() {
        let pattern = PatternFill {
            rows: [0xc0, 0, 0, 0, 0, 0, 0, 0],
            foreground: Rgb::BLACK,
            background: Rgb::WHITE,
        };
        let (id, defs) = pattern_definition(&pattern, (0.0, 0.0));
        assert!(defs.contains(&format!("<pattern id=\"{id}\" patternUnits=\"userSpaceOnUse\"")));
        assert!(defs.contains("width=\"8\" height=\"8\""), "{defs}");
        assert!(defs.contains("fill=\"#ffffff\""), "{defs}");
        assert!(
            defs.contains("<path d=\"M0 0h2v1h-2z\" fill=\"#000000\"/>"),
            "{defs}"
        );
        assert_eq!(
            pattern_definition(&pattern, (0.0, 0.0)).0,
            id,
            "same pattern, same id"
        );
        let (moved, defs) = pattern_definition(&pattern, (13.0, 20.5));
        assert_ne!(moved, id, "another origin, another tile");
        assert!(
            defs.contains(" x=\"13\" y=\"20.5\" "),
            "the tiles start at the shape: {defs}"
        );
    }

    #[test]
    fn rotation_turns_the_other_way_round_in_svg() {
        let turn = Rotation::about(30.0, (10.0, 20.0));
        assert_eq!(
            rotation_attribute(turn.as_ref()),
            " transform=\"rotate(-30 10 20)\""
        );
        assert_eq!(rotation_attribute(None), "");
    }
}
