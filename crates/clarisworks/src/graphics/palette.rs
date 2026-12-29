//! The default colour palette and pattern coverage used by graphic styles.
//!
//! Facts (`docs/format/graphics.md`): from generation 2 on, a colour byte
//! indexes a 256-entry palette: 16 fixed colours, the 6×6×6 web cube in
//! descending order without white, black and the 16 fixed colours, then
//! red, green, blue and grey ramps. Checked against libmwaw's default list
//! (`ClarisWksStyleManager`) and the colours its debug dumps print.

use crate::graphics::style::Rgb;

const FIXED: [u32; 16] = [
    0xff_ffff, 0x00_0000, 0x77_7777, 0x55_5555, 0xff_ff00, 0xff_6600, 0xdd_0000, 0xff_0099, 0x66_0099,
    0x00_00dd, 0x00_99ff, 0x00_ee00, 0x00_6600, 0x66_3300, 0x99_6633, 0xbb_bbbb,
];
const CUBE_LEVELS: [u32; 6] = [0xff, 0xcc, 0x99, 0x66, 0x33, 0x00];
const RED_GREEN_RAMP: [u32; 9] = [0xdd, 0xbb, 0xaa, 0x88, 0x77, 0x55, 0x44, 0x22, 0x11];
const BLUE_RAMP: [u32; 9] = [0xee, 0xbb, 0xaa, 0x88, 0x77, 0x55, 0x44, 0x22, 0x11];
const GREY_RAMP: [u32; 7] = [0xee, 0xdd, 0xaa, 0x88, 0x44, 0x22, 0x11];

/// The colour for palette `index`, or `None` outside the palette.
/// Generation 1 used a different 81-colour palette; only white (0) and
/// black (1) are known for it.
#[must_use]
pub fn palette_color(index: u8, generation_one: bool) -> Option<Rgb> {
    if generation_one {
        return [0xff_ffff, 0].get(usize::from(index)).map(|&v| rgb(v));
    }
    default_palette().get(usize::from(index)).map(|&v| rgb(v))
}

fn rgb(value: u32) -> Rgb {
    let [_, r, g, b] = value.to_be_bytes();
    Rgb(r, g, b)
}

fn default_palette() -> Vec<u32> {
    let mut colors = FIXED.to_vec();
    for r in CUBE_LEVELS {
        for g in CUBE_LEVELS {
            for b in CUBE_LEVELS {
                let value = (r << 16) | (g << 8) | b;
                if value != 0xff_ffff && value != 0 && !FIXED.contains(&value) {
                    colors.push(value);
                }
            }
        }
    }
    colors.extend(RED_GREEN_RAMP.iter().map(|v| v << 16));
    colors.extend(RED_GREEN_RAMP.iter().map(|v| v << 8));
    colors.extend(BLUE_RAMP);
    colors.extend(GREY_RAMP.iter().map(|v| v * 0x01_0101));
    colors
}

/// Foreground pixels (of 64) in each default 8×8 pattern, pattern 1 first.
/// Pattern 1 means "none" (transparent), pattern 2 is solid.
const PATTERN_COVERAGE: [u8; 64] = [
    0, 64, 62, 60, 56, 48, 32, 16, 16, 12, 12, 8, 4, 4, 2, 1, 48, 32, 16, 24, 16, 8, 16, 8, 48, 32, 16, 24,
    16, 8, 16, 8, 48, 32, 32, 32, 32, 16, 16, 15, 40, 24, 8, 16, 14, 14, 8, 6, 32, 36, 28, 24, 14, 18, 12, 6,
    38, 36, 33, 22, 20, 16, 16, 15,
];

/// Share of foreground in pattern `id` (1-based), or `None` for an unknown id.
#[must_use]
pub fn pattern_coverage(id: u8) -> Option<f32> {
    let index = usize::from(id).checked_sub(1)?;
    PATTERN_COVERAGE.get(index).map(|&n| f32::from(n) / 64.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_the_256_colour_default_palette() {
        assert_eq!(default_palette().len(), 256);
        assert_eq!(palette_color(16, false), Some(Rgb(0xff, 0xff, 0xcc)));
        assert_eq!(palette_color(15, false), Some(Rgb(0xbb, 0xbb, 0xbb)));
        assert_eq!(palette_color(255, false), Some(Rgb(0x11, 0x11, 0x11)));
        assert_eq!(palette_color(2, true), None);
    }

    #[test]
    fn knows_none_and_solid_patterns() {
        assert_eq!(pattern_coverage(1), Some(0.0));
        assert_eq!(pattern_coverage(2), Some(1.0));
        assert_eq!(pattern_coverage(0), None);
        assert_eq!(pattern_coverage(65), None);
    }
}
