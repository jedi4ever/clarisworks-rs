//! The 32 built-in gradients (ids 0–31), which files use without storing them.
//! Source: libmwaw `ClarisWksStyleManager` default gradient list (shape, colour
//! count, angle, focus, centre box and colours of each entry; colours it leaves
//! unset are black, the second one white). Checked on the private set: the
//! two ids in use (24, 30) match the application's saved previews.

use super::colors::Rgb;
use super::gradient::{Gradient, GradientShape};

use GradientShape::{Linear, Radial, Rectangular};

/// One built-in entry: shape, angle, focus, centre box, colours (0xRRGGBB).
type Entry = (GradientShape, i16, f32, [i16; 4], &'static [u32]);

const BLACK_WHITE: &[u32] = &[0x00_0000, 0xff_ffff];
const NO_BOX: [i16; 4] = [0; 4];

const BUILT_IN: [Entry; 32] = [
    (Linear, 0, 1.0, NO_BOX, BLACK_WHITE),
    (Linear, 180, 1.0, NO_BOX, BLACK_WHITE),
    (Linear, 90, 0.0, NO_BOX, BLACK_WHITE),
    (Linear, 315, 1.0, NO_BOX, BLACK_WHITE),
    (Linear, 225, 1.0, NO_BOX, BLACK_WHITE),
    (Rectangular, 0, 0.0, [79, 80, 79, 80], BLACK_WHITE),
    (Rectangular, 0, 0.0, [81, 20, 81, 20], BLACK_WHITE),
    (Rectangular, 0, 0.0, [50, 50, 50, 50], BLACK_WHITE),
    (Linear, 90, 1.0, NO_BOX, BLACK_WHITE),
    (Linear, 270, 0.979_172, NO_BOX, BLACK_WHITE),
    (Linear, 0, 0.0, NO_BOX, BLACK_WHITE),
    (Linear, 45, 1.0, NO_BOX, BLACK_WHITE),
    (Linear, 135, 1.0, NO_BOX, BLACK_WHITE),
    (Rectangular, 0, 0.0, [22, 77, 23, 77], BLACK_WHITE),
    (Rectangular, 0, 0.0, [22, 22, 22, 22], BLACK_WHITE),
    (Radial, 0, 0.0, [51, 50, 51, 50], BLACK_WHITE),
    (
        Rectangular,
        0,
        0.0,
        [79, 15, 86, 22],
        &[0x00_0000, 0xaa_0000, 0xcc_3300],
    ),
    (
        Linear,
        0,
        1.0,
        NO_BOX,
        &[0xff_33cc, 0xdd_0000, 0xdd_0000, 0x00_0000],
    ),
    (Linear, 112, 0.808_35, NO_BOX, &[0x00_00dd, 0x00_0077, 0xff_3333]),
    (
        Radial,
        332,
        0.0,
        [77, 71, 77, 71],
        &[0xff_ff00, 0xff_3300, 0x99_00cc, 0x00_00dd],
    ),
    (Linear, 270, 0.625, NO_BOX, &[0x00_0000, 0x00_00dd, 0x00_cccc]),
    (Linear, 270, 0.229_172, NO_BOX, &[0x00_00aa, 0xdd_dddd]),
    (Linear, 90, 0.729_172, NO_BOX, &[0xff_ffff, 0xff_ffff, 0x99_99ff]),
    (
        Rectangular,
        0,
        0.0,
        [41, 40, 62, 62],
        &[0xff_ffff, 0xcc_ffff, 0x99_ffff, 0x66_ffff],
    ),
    (Linear, 90, 0.854_172, NO_BOX, &[0x00_0000, 0xdd_0000, 0xff_cc00]),
    (
        Linear,
        315,
        0.633_453,
        NO_BOX,
        &[0xcc_3300, 0xff_6600, 0xff_cc00, 0xff_ff00],
    ),
    (Linear, 45, 0.721_832, NO_BOX, &[0x00_0000, 0x00_00dd, 0xff_0099]),
    (Linear, 180, 1.0, NO_BOX, &[0x00_0000, 0x00_00dd, 0x99_00cc]),
    (
        Linear,
        90,
        0.819_87,
        NO_BOX,
        &[0x00_0000, 0x99_00cc, 0x99_33ff, 0x66_ffff],
    ),
    (
        Linear,
        270,
        0.916_672,
        NO_BOX,
        &[0x00_66ff, 0x00_ccff, 0xff_ffcc, 0xff_6633],
    ),
    (Rectangular, 0, 0.0, [0, 88, 12, 100], &[0xff_6600, 0xff_ff00]),
    (
        Rectangular,
        0,
        0.0,
        [99, 52, 100, 54],
        &[0xff_ffff, 0xff_ffcc, 0xff_ff66, 0xff_cc00],
    ),
];

/// Built-in gradient `id` (0–31).
#[must_use]
pub fn built_in_gradient(id: u8) -> Option<Gradient> {
    let &(shape, angle, focus, centre, colors) = BUILT_IN.get(usize::from(id))?;
    Some(Gradient {
        shape,
        colors: colors.iter().map(|&c| Rgb::from_u32(c)).collect(),
        angle,
        focus,
        centre,
    })
}
