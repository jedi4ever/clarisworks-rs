//! Paints and transforms of a [`crate::model::ShapeItem`] beyond plain colours and
//! gradients: tiled two-colour QuickDraw patterns and rotation about a centre.

use crate::style::Rgb;

/// Side of a pattern tile in points: one pattern pixel is one 72-dpi screen pixel.
pub const PATTERN_TILE: f32 = 8.0;

/// An 8×8 two-colour pattern tiled over a surface or a line, aligned to the page's
/// top-left corner (QuickDraw aligns patterns to the window, not to the shape).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PatternFill {
    /// Rows from the top; bit 7 is the left pixel; a set bit paints `foreground`.
    pub rows: [u8; 8],
    /// Colour of the set bits.
    pub foreground: Rgb,
    /// Colour of the clear bits.
    pub background: Rgb,
}

impl PatternFill {
    /// Horizontal runs of foreground pixels as `(x, y, width)` in tile pixels.
    #[must_use]
    pub fn foreground_runs(&self) -> Vec<(u8, u8, u8)> {
        let mut runs = Vec::new();
        for (y, row) in (0u8..).zip(self.rows) {
            let mut x = 0u8;
            while x < 8 {
                if row & (0x80 >> x) == 0 {
                    x += 1;
                    continue;
                }
                let start = x;
                while x < 8 && row & (0x80 >> x) != 0 {
                    x += 1;
                }
                runs.push((start, y, x - start));
            }
        }
        runs
    }
}

/// A rotation of the whole shape about `centre` (page points).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rotation {
    /// Degrees counter-clockwise on the page, as AppleWorks stores them.
    pub degrees: f32,
    /// The centre of rotation, in page points.
    pub centre: (f32, f32),
}

impl Rotation {
    /// The rotation for `degrees` about `centre`, `None` for no turn (a multiple of 360).
    #[must_use]
    pub fn about(degrees: f32, centre: (f32, f32)) -> Option<Rotation> {
        (degrees % 360.0 != 0.0).then_some(Rotation { degrees, centre })
    }

    /// The affine matrix `[a b c d e f]` mapping unrotated page points (y down) to
    /// rotated ones: `x' = a x + c y + e`, `y' = b x + d y + f`.
    #[must_use]
    pub fn matrix(&self) -> [f32; 6] {
        // Counter-clockwise on a y-down page is a negative angle in the y-down matrix.
        let (sin, cos) = (-self.degrees).to_radians().sin_cos();
        let (cx, cy) = self.centre;
        [
            cos,
            sin,
            -sin,
            cos,
            cx - cos * cx + sin * cy,
            cy - sin * cx - cos * cy,
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn apply(m: [f32; 6], p: (f32, f32)) -> (f32, f32) {
        (m[0] * p.0 + m[2] * p.1 + m[4], m[1] * p.0 + m[3] * p.1 + m[5])
    }

    #[test]
    fn a_quarter_turn_moves_the_right_edge_to_the_top() {
        let turn = Rotation::about(90.0, (10.0, 10.0)).expect("turns");
        let (x, y) = apply(turn.matrix(), (20.0, 10.0));
        assert!((x - 10.0).abs() < 1e-4 && (y - 0.0).abs() < 1e-4, "{x},{y}");
        let (x, y) = apply(turn.matrix(), (10.0, 10.0));
        assert!((x - 10.0).abs() < 1e-4 && (y - 10.0).abs() < 1e-4);
    }

    #[test]
    fn whole_turns_are_no_rotation() {
        assert_eq!(Rotation::about(0.0, (1.0, 1.0)), None);
        assert_eq!(Rotation::about(360.0, (1.0, 1.0)), None);
        assert!(Rotation::about(-45.0, (1.0, 1.0)).is_some());
    }

    #[test]
    fn foreground_runs_join_neighbouring_pixels() {
        let pattern = PatternFill {
            rows: [0xc1, 0, 0, 0, 0, 0, 0, 0xff],
            foreground: Rgb::BLACK,
            background: Rgb::BLACK,
        };
        assert_eq!(pattern.foreground_runs(), vec![(0, 0, 2), (7, 0, 1), (0, 7, 8)]);
    }
}
