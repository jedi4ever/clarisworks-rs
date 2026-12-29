//! Line and fill style of a graphic object (libmwaw `ClarisWksGraph::readGroupDef`).

use crate::graphics::palette::{palette_color, pattern_coverage};
use serde::Serialize;

/// An sRGB colour.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Rgb(pub u8, pub u8, pub u8);

impl Rgb {
    /// `#rrggbb`.
    #[must_use]
    pub fn hex(self) -> String {
        format!("#{:02x}{:02x}{:02x}", self.0, self.1, self.2)
    }

    /// This colour drawn as a pattern covering `share` of the pixels on white.
    // Channels stay within 0..=255, so the casts cannot truncate.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    #[must_use]
    pub fn on_white(self, share: f32) -> Rgb {
        let mix = |c: u8| (f32::from(c) * share + 255.0 * (1.0 - share)).round() as u8;
        Rgb(mix(self.0), mix(self.1), mix(self.2))
    }
}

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
    pub fn from_bytes(raw: &StyleBytes, generation_one: bool) -> GraphicStyle {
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
            line_color: palette_color(raw.line_color, generation_one),
            fill_color: palette_color(raw.fill_color, generation_one),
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
                mixed && self.fill_color != Some(Rgb(0xff, 0xff, 0xff))
            }
        }
    }

    /// The line colour as it looks on screen (pattern averaged on white).
    #[must_use]
    pub fn line_paint(&self) -> Option<Rgb> {
        paint(self.line_color, self.line_pattern)
    }

    /// The fill colour as it looks on screen; gradients and wallpapers
    /// fall back to the plain colour.
    #[must_use]
    pub fn fill_paint(&self) -> Option<Rgb> {
        match self.fill_kind {
            FillKind::Pattern => paint(self.fill_color, self.fill_pattern),
            _ => self.fill_color,
        }
    }
}

fn paint(color: Option<Rgb>, pattern: u8) -> Option<Rgb> {
    let color = color?;
    Some(pattern_coverage(pattern).map_or(color, |share| color.on_white(share)))
}
