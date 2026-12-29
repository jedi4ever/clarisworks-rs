//! Line and fill style of a graphic object (libmwaw `ClarisWksGraph::readGroupDef`).

use crate::graphics::pattern::{is_two_colour_pattern, pattern_coverage, pattern_rows};
use crate::graphics::wallpaper::wallpaper_colour;
use crate::{palette_color, Generation, Rgb};
use serde::Serialize;

const WHITE: Rgb = Rgb {
    r: 0xff,
    g: 0xff,
    b: 0xff,
};

/// How text flows around the object (low two bits of record byte 1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Wrap {
    None,
    Regular,
    Irregular,
    Unknown(u8),
}

/// What fills the object's surface (record byte 1 bits 2.., zone-type bit 0x10).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum FillKind {
    /// Colour plus one of the 64 patterns.
    Pattern,
    /// A wallpaper texture; `fill_pattern` is its index.
    Wallpaper,
    /// A gradient; `fill_pattern` is its index.
    Gradient,
    Unknown(u8),
}

/// The decoded style, with the raw indexes kept.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct GraphicStyle {
    /// Pen width in points; 0 draws no line.
    pub line_width: f32,
    pub line_color_index: u8,
    pub fill_color_index: u8,
    /// Palette colours, `None` when the index is outside the known palette.
    pub line_color: Option<Rgb>,
    pub fill_color: Option<Rgb>,
    /// Pattern ids (1 = none, 2 = solid).
    pub line_pattern: u8,
    pub fill_pattern: u8,
    pub fill_kind: FillKind,
    pub wrap: Wrap,
    /// Arrow heads at the start and end of a line.
    pub arrows: (bool, bool),
}

/// The raw style bytes of a record.
pub struct StyleBytes {
    pub flags: u8,
    pub zone_type: u8,
    pub line_width: i8,
    pub line_color: u8,
    pub fill_color: u8,
    pub line_pattern: u8,
    pub fill_pattern: u8,
}

impl GraphicStyle {
    #[must_use]
    pub fn from_bytes(raw: &StyleBytes, generation: Generation) -> GraphicStyle {
        let generation_one = generation == Generation::ClarisWorks1;
        let fill_kind = match (raw.flags >> 2, raw.zone_type & 0x10 != 0) {
            (0, false) => FillKind::Pattern,
            (0, true) => FillKind::Gradient,
            (1, _) if !generation_one => FillKind::Wallpaper,
            (other, _) => FillKind::Unknown(other),
        };
        GraphicStyle {
            line_width: f32::from(raw.line_width.max(0)),
            line_color_index: raw.line_color,
            fill_color_index: raw.fill_color,
            line_color: palette_color(generation, raw.line_color),
            fill_color: palette_color(generation, raw.fill_color),
            line_pattern: raw.line_pattern,
            fill_pattern: raw.fill_pattern,
            fill_kind,
            wrap: match raw.flags & 3 {
                0 => Wrap::None,
                1 => Wrap::Regular,
                2 => Wrap::Irregular,
                other => Wrap::Unknown(other),
            },
            arrows: (raw.zone_type & 0x40 != 0, raw.zone_type & 0x80 != 0),
        }
    }

    /// True when a line is drawn: a width and a pattern other than "none".
    #[must_use]
    pub fn has_line(&self) -> bool {
        self.line_width > 0.0 && self.line_pattern != 1
    }

    /// True when the surface is painted.
    #[must_use]
    pub fn has_fill(&self) -> bool {
        self.fill_kind != FillKind::Pattern || self.fill_pattern != 1
    }

    /// True when the surface is a gradient, a wallpaper, or a two-colour
    /// pattern (not none, solid or blank, and not on a white colour).
    #[must_use]
    pub fn has_textured_fill(&self) -> bool {
        match self.fill_kind {
            FillKind::Gradient | FillKind::Wallpaper => true,
            FillKind::Unknown(_) => false,
            FillKind::Pattern => {
                let mixed = pattern_coverage(self.fill_pattern).is_some_and(|c| c > 0.0 && c < 1.0);
                mixed && self.fill_color != Some(WHITE)
            }
        }
    }

    /// The rows of the two-colour pattern the surface is painted with (`fill_color` on
    /// white); `None` for none, solid, unknown patterns, gradients and wallpapers.
    #[must_use]
    pub fn fill_pattern_rows(&self) -> Option<[u8; 8]> {
        let patterned = self.fill_kind == FillKind::Pattern && is_two_colour_pattern(self.fill_pattern);
        patterned.then(|| pattern_rows(self.fill_pattern)).flatten()
    }

    /// The rows of the two-colour pattern the line is drawn with (`line_color` on white).
    #[must_use]
    pub fn line_pattern_rows(&self) -> Option<[u8; 8]> {
        is_two_colour_pattern(self.line_pattern)
            .then(|| pattern_rows(self.line_pattern))
            .flatten()
    }

    /// The line colour as it looks on screen (pattern averaged on white).
    #[must_use]
    pub fn line_paint(&self) -> Option<Rgb> {
        paint(self.line_color, self.line_pattern)
    }

    /// The fill colour as it looks on screen; wallpapers give their mean colour
    /// ([`crate::graphics::wallpaper_colour`]), gradients fall back to the plain colour.
    #[must_use]
    pub fn fill_paint(&self) -> Option<Rgb> {
        match self.fill_kind {
            FillKind::Pattern => paint(self.fill_color, self.fill_pattern),
            FillKind::Wallpaper => wallpaper_colour(self.fill_pattern)
                .map(|(r, g, b)| Rgb { r, g, b })
                .or(self.fill_color),
            _ => self.fill_color,
        }
    }
}

fn paint(color: Option<Rgb>, pattern: u8) -> Option<Rgb> {
    let color = color?;
    Some(pattern_coverage(pattern).map_or(color, |share| color.on_white(share)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn style(flags: u8, zone_type: u8, line_pattern: u8, fill_pattern: u8) -> GraphicStyle {
        let raw = StyleBytes {
            flags,
            zone_type,
            line_width: 1,
            line_color: 0,
            fill_color: 0,
            line_pattern,
            fill_pattern,
        };
        GraphicStyle::from_bytes(&raw, Generation::AppleWorks6)
    }

    #[test]
    fn only_two_colour_patterns_have_rows() {
        assert_eq!(style(0, 0, 2, 7).fill_pattern_rows().map(|r| r[0]), Some(0xaa));
        assert_eq!(style(0, 0, 2, 2).fill_pattern_rows(), None, "solid");
        assert_eq!(style(0, 0, 2, 1).fill_pattern_rows(), None, "none");
        assert_eq!(style(0, 0x10, 2, 7).fill_pattern_rows(), None, "gradient id");
        assert_eq!(style(4, 0, 2, 7).fill_pattern_rows(), None, "wallpaper id");
        assert_eq!(style(0, 0, 23, 2).line_pattern_rows().map(|r| r[0]), Some(0xff));
        assert_eq!(style(0, 0, 2, 2).line_pattern_rows(), None);
    }

    #[test]
    fn wallpapers_paint_their_mean_colour() {
        let paper = style(4, 0, 2, 2);
        assert_eq!(paper.fill_kind, FillKind::Wallpaper);
        assert_eq!(paper.fill_paint(), Some(Rgb { r: 0, g: 0, b: 0xcd }));
        assert_eq!(style(4, 0, 2, 99).fill_paint(), style(4, 0, 2, 99).fill_color);
    }
}
