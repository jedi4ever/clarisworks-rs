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

pub use super::wrap_and_fill::{FillKind, Wrap};

/// The decoded style, with the raw indexes kept.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct GraphicStyle {
    /// Pen width in points (8.8 fixed point in the file, so a hairline is 4/256 point);
    /// 0 draws no line.
    pub line_width: f32,
    /// Palette index of the line colour.
    pub line_color_index: u8,
    /// Palette index of the fill colour.
    pub fill_color_index: u8,
    /// Palette colour of the line, `None` when the index is outside the known palette.
    pub line_color: Option<Rgb>,
    /// Palette colour of the fill, `None` outside the known palette.
    pub fill_color: Option<Rgb>,
    /// Pattern ids (1 = none, 2 = solid).
    pub line_pattern: u8,
    /// Fill pattern id, or the wallpaper or gradient index (see `fill_kind`).
    pub fill_pattern: u8,
    /// What fills the surface.
    pub fill_kind: FillKind,
    /// How text flows around the object.
    pub wrap: Wrap,
    /// Points kept free between the object and the text wrapping around it (record byte 39,
    /// ClarisWorks 5 and AppleWorks 6; AppleWorks's default is 5); `None` when not stored.
    pub wrap_gutter: Option<u8>,
    /// Arrow heads at the start and end of a line.
    pub arrows: (bool, bool),
}

/// The raw style bytes of a record.
pub(crate) struct StyleBytes {
    pub flags: u8,
    pub zone_type: u8,
    /// 8.8 fixed point (libmwaw reads only the high byte).
    pub line_width: i16,
    pub line_color: u8,
    pub fill_color: u8,
    pub line_pattern: u8,
    pub fill_pattern: u8,
}

impl GraphicStyle {
    /// Decodes the raw style bytes of an object record of `generation`.
    #[must_use]
    pub(crate) fn from_bytes(raw: &StyleBytes, generation: Generation) -> GraphicStyle {
        let generation_one = generation == Generation::ClarisWorks1;
        let fill_kind = match (raw.flags >> 2, raw.zone_type & 0x10 != 0) {
            (0, false) => FillKind::Pattern,
            (0, true) => FillKind::Gradient,
            (1, _) if !generation_one => FillKind::Wallpaper,
            (other, _) => FillKind::Unknown(other),
        };
        GraphicStyle {
            line_width: f32::from(raw.line_width.max(0)) / 256.0,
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
            wrap_gutter: None,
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
#[path = "style_test.rs"]
mod tests;
