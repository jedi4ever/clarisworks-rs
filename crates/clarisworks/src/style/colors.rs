//! Character colours: the run's colour byte indexes a palette.
//!
//! No corpus file stores its own palette (the `ColorList` block after the
//! `PrintInfo` is empty in all 349), so the defaults are used. Source of the
//! palettes: libmwaw `ClarisWksStyleManager` (`setDefaultColorList`,
//! `getColor`); layout in `docs/format/styles.md`.

use crate::Generation;
use serde::Serialize;

/// An sRGB colour, 8 bits per channel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Rgb {
    /// Red channel.
    pub r: u8,
    /// Green channel.
    pub g: u8,
    /// Blue channel.
    pub b: u8,
}

impl Rgb {
    pub(crate) const fn from_u32(value: u32) -> Rgb {
        let [_, r, g, b] = value.to_be_bytes();
        Rgb { r, g, b }
    }

    /// `#rrggbb`.
    #[must_use]
    pub fn hex(self) -> String {
        format!("#{:02x}{:02x}{:02x}", self.r, self.g, self.b)
    }

    /// This colour drawn as a pattern covering `share` of the pixels on white
    /// (how a graphics fill pattern looks from a distance).
    // Channels stay within 0..=255, so the casts cannot truncate.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    #[must_use]
    pub fn on_white(self, share: f32) -> Rgb {
        let mix = |c: u8| (f32::from(c) * share + 255.0 * (1.0 - share)).round() as u8;
        Rgb {
            r: mix(self.r),
            g: mix(self.g),
            b: mix(self.b),
        }
    }
}

/// The colour at `index` in the generation's default palette.
#[must_use]
pub fn palette_color(generation: Generation, index: u8) -> Option<Rgb> {
    let table: &[u32] = match generation {
        Generation::ClarisWorks1 => &PALETTE_V1,
        _ => &PALETTE_V2,
    };
    table.get(usize::from(index)).map(|v| Rgb::from_u32(*v))
}

/// ClarisWorks 1: 81 colours (white, black, greys, then hues).
// Colours read best as six hex digits, like #rrggbb.
#[allow(clippy::unreadable_literal)]
const PALETTE_V1: [u32; 81] = [
    0xffffff, 0x000000, 0x222222, 0x444444, 0x555555, 0x888888, 0xbbbbbb, 0xdddddd, 0xeeeeee, //
    0x440000, 0x663300, 0x996600, 0x002200, 0x003333, 0x003399, 0x000055, 0x330066, 0x660066, //
    0x770000, 0x993300, 0xcc9900, 0x004400, 0x336666, 0x0033ff, 0x000077, 0x660099, 0x990066, //
    0xaa0000, 0xcc3300, 0xffcc00, 0x006600, 0x006666, 0x0066ff, 0x0000aa, 0x663399, 0xcc0099, //
    0xdd0000, 0xff3300, 0xffff00, 0x008800, 0x009999, 0x0099ff, 0x0000dd, 0x9900cc, 0xff0099, //
    0xff3333, 0xff6600, 0xffff33, 0x00ee00, 0x00cccc, 0x00ccff, 0x3366ff, 0x9933ff, 0xff33cc, //
    0xff6666, 0xff6633, 0xffff66, 0x66ff66, 0x66cccc, 0x66ffff, 0x3399ff, 0x9966ff, 0xff66ff, //
    0xff9999, 0xff9966, 0xffff99, 0x99ff99, 0x66ffcc, 0x99ffff, 0x66ccff, 0x9999ff, 0xff99ff, //
    0xffcccc, 0xffcc99, 0xffffcc, 0xccffcc, 0x99ffcc, 0xccffff, 0x99ccff, 0xccccff, 0xffccff,
];

/// ClarisWorks 2 and later: 16 named colours, the 6×6×6 colour cube
/// (channel levels ff, cc, 99, 66, 33, 00; blue changes fastest) without
/// the colours already among the 16, then red, green, blue and grey ramps.
// Colours read best as six hex digits, like #rrggbb.
#[allow(clippy::unreadable_literal)]
const PALETTE_V2: [u32; 256] = build_v2_palette();

// Colours read best as six hex digits, like #rrggbb.
#[allow(clippy::unreadable_literal)]
const NAMED: [u32; 16] = [
    0xffffff, 0x000000, 0x777777, 0x555555, 0xffff00, 0xff6600, 0xdd0000, 0xff0099, //
    0x660099, 0x0000dd, 0x0099ff, 0x00ee00, 0x006600, 0x663300, 0x996633, 0xbbbbbb,
];
const CUBE_LEVELS: [u32; 6] = [0xff, 0xcc, 0x99, 0x66, 0x33, 0x00];
const RED_GREEN_RAMP: [u32; 9] = [0xdd, 0xbb, 0xaa, 0x88, 0x77, 0x55, 0x44, 0x22, 0x11];
const BLUE_RAMP: [u32; 9] = [0xee, 0xbb, 0xaa, 0x88, 0x77, 0x55, 0x44, 0x22, 0x11];
const GREY_RAMP: [u32; 7] = [0xee, 0xdd, 0xaa, 0x88, 0x44, 0x22, 0x11];

const fn is_named(color: u32) -> bool {
    let mut i = 0;
    while i < NAMED.len() {
        if NAMED[i] == color {
            return true;
        }
        i += 1;
    }
    false
}

const fn build_v2_palette() -> [u32; 256] {
    let mut out = [0u32; 256];
    let mut n = 0;
    while n < NAMED.len() {
        out[n] = NAMED[n];
        n += 1;
    }
    let mut cube = 0;
    while cube < 216 {
        let color = (CUBE_LEVELS[cube / 36] << 16) | (CUBE_LEVELS[cube / 6 % 6] << 8) | CUBE_LEVELS[cube % 6];
        if !is_named(color) {
            out[n] = color;
            n += 1;
        }
        cube += 1;
    }
    let mut i = 0;
    while i < 9 {
        out[n + i] = RED_GREEN_RAMP[i] << 16;
        out[n + 9 + i] = RED_GREEN_RAMP[i] << 8;
        out[n + 18 + i] = BLUE_RAMP[i];
        i += 1;
    }
    n += 27;
    i = 0;
    while i < GREY_RAMP.len() {
        out[n + i] = GREY_RAMP[i] * 0x01_0101;
        i += 1;
    }
    out
}

#[cfg(test)]
// Colours read best as six hex digits, like #rrggbb.
#[allow(clippy::unreadable_literal)]
mod tests {
    use super::*;

    fn hex(generation: Generation, index: u8) -> u32 {
        let c = palette_color(generation, index).unwrap();
        u32::from_be_bytes([0, c.r, c.g, c.b])
    }

    #[test]
    fn the_v2_palette_starts_with_named_colours_and_ends_with_grey() {
        let g = Generation::ClarisWorks5;
        assert_eq!((hex(g, 0), hex(g, 1), hex(g, 6)), (0xffffff, 0, 0xdd0000));
        assert_eq!((hex(g, 16), hex(g, 17)), (0xffffcc, 0xffff99));
        assert_eq!((hex(g, 221), hex(g, 222)), (0x000033, 0xdd0000));
        assert_eq!(
            (hex(g, 248), hex(g, 249), hex(g, 255)),
            (0x11, 0xeeeeee, 0x111111)
        );
    }

    #[test]
    fn the_v2_palette_holds_each_colour_once_and_reads_as_hex() {
        // Built again at run time: the 16 named colours, the 206 cube colours not among
        // them, the three 9-step ramps and 7 greys fill all 256 slots.
        let built = build_v2_palette();
        assert_eq!(built, PALETTE_V2);
        let distinct: std::collections::HashSet<u32> = built[..222].iter().copied().collect();
        assert_eq!(distinct.len(), 222);
        assert!(is_named(0x00_dd_00_00) && !is_named(0x00_ff_cc_00));
        let c = palette_color(Generation::ClarisWorks5, 6).unwrap();
        assert_eq!(c.hex(), "#dd0000");
    }

    #[test]
    fn the_v1_palette_has_81_colours() {
        let g = Generation::ClarisWorks1;
        assert_eq!((hex(g, 1), hex(g, 38), hex(g, 80)), (0, 0xffff00, 0xffccff));
        assert_eq!(palette_color(g, 81), None);
    }
}
