//! Gradient fills of graphic objects (`clarisworks::Gradient`) as page geometry and
//! colour stops (`docs/format/graphics.md`, Gradients).
//!
//! - Linear: the first colour starts at the edge the angle points away from (90°: the
//!   bottom); the colours spread evenly over the `focus` share of the axis and the last
//!   one fills the rest. A focus near 0 mirrors the colours around the middle.
//! - Radial and rectangular: the last colour at the centre box, the first at the corner
//!   farthest from it; rectangles are drawn as circles (PDF and SVG have no
//!   rectangular gradient).

use super::shapes::pdf_rgb;
use crate::model::{GradientFill, GradientGeometry, Rect};
use crate::style::Rgb;
use clarisworks::{Gradient, GradientShape};

/// Focus values at or below this mirror the colours.
const MIRRORED_FOCUS: f32 = 0.05;

/// The fill for `gradient` painted over the box `rect`.
#[must_use]
pub fn gradient_fill(gradient: &Gradient, rect: Rect) -> GradientFill {
    let colours: Vec<Rgb> = gradient.colors.iter().copied().map(pdf_rgb).collect();
    match gradient.shape {
        GradientShape::Linear => linear(gradient, rect, &colours),
        GradientShape::Radial | GradientShape::Rectangular => radial(gradient, rect, &colours),
    }
}

/// The average of the colours, for writers or viewers that draw no gradient.
// Means of u8 channels stay within u8.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
#[must_use]
pub fn mean_colour(gradient: &Gradient) -> Rgb {
    let n = gradient.colors.len().max(1) as u32;
    let mean = |channel: fn(&clarisworks::Rgb) -> u8| -> u8 {
        (gradient.colors.iter().map(|c| u32::from(channel(c))).sum::<u32>() / n) as u8
    };
    Rgb {
        red: mean(|c| c.r),
        green: mean(|c| c.g),
        blue: mean(|c| c.b),
    }
}

// Colour counts are 2..=4.
#[allow(clippy::cast_precision_loss)]
fn spread(colours: &[Rgb], span: f32) -> Vec<(f32, Rgb)> {
    let last = colours.len().saturating_sub(1).max(1) as f32;
    colours
        .iter()
        .enumerate()
        .map(|(i, &c)| (span * i as f32 / last, c))
        .collect()
}

fn linear(gradient: &Gradient, rect: Rect, colours: &[Rgb]) -> GradientFill {
    let angle = f32::from(gradient.angle).to_radians();
    let direction = (angle.cos(), -angle.sin());
    let centre = (rect.x + rect.width / 2.0, rect.y + rect.height / 2.0);
    let reach = f32::midpoint(rect.width * direction.0.abs(), rect.height * direction.1.abs());
    let at = |d: f32| (centre.0 + direction.0 * d, centre.1 + direction.1 * d);
    let stops = if gradient.focus <= MIRRORED_FOCUS {
        let mut stops = spread(colours, 0.5);
        let back: Vec<(f32, Rgb)> = stops.iter().rev().skip(1).map(|&(o, c)| (1.0 - o, c)).collect();
        stops.extend(back);
        stops
    } else {
        spread(colours, gradient.focus.min(1.0))
    };
    GradientFill {
        geometry: GradientGeometry::Linear {
            from: at(-reach),
            to: at(reach),
        },
        stops,
    }
}

fn radial(gradient: &Gradient, rect: Rect, colours: &[Rgb]) -> GradientFill {
    let (fx, fy) = gradient.centre_point();
    let centre = (
        rect.x + rect.width * fx.clamp(0.0, 1.0),
        rect.y + rect.height * fy.clamp(0.0, 1.0),
    );
    let dx = (centre.0 - rect.x).max(rect.x + rect.width - centre.0);
    let dy = (centre.1 - rect.y).max(rect.y + rect.height - centre.1);
    let inside_out: Vec<Rgb> = colours.iter().rev().copied().collect();
    GradientFill {
        geometry: GradientGeometry::Radial {
            centre,
            radius: dx.hypot(dy).max(1.0),
        },
        stops: spread(&inside_out, 1.0),
    }
}

#[cfg(test)]
#[path = "gradient_fill_test.rs"]
mod tests;
