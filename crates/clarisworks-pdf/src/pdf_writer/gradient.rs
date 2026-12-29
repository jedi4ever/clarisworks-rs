//! Gradient fills as PDF shadings (axial for linear, radial for radial).

use crate::model::{GradientFill, GradientGeometry};
use krilla::color::rgb;
use krilla::geom::Transform;
use krilla::num::NormalizedF32;
use krilla::paint::{Fill, FillRule, LinearGradient, Paint, RadialGradient, SpreadMethod, Stop};

/// The fill that paints `gradient`.
#[must_use]
pub fn gradient_paint(gradient: &GradientFill) -> Fill {
    let stops: Vec<Stop> = gradient
        .stops
        .iter()
        .map(|(offset, color)| Stop {
            offset: NormalizedF32::new(offset.clamp(0.0, 1.0)).unwrap_or(NormalizedF32::ZERO),
            color: rgb::Color::new(color.red, color.green, color.blue).into(),
            opacity: NormalizedF32::ONE,
        })
        .collect();
    let paint: Paint = match gradient.geometry {
        GradientGeometry::Linear { from, to } => LinearGradient {
            x1: from.0,
            y1: from.1,
            x2: to.0,
            y2: to.1,
            transform: Transform::identity(),
            spread_method: SpreadMethod::Pad,
            stops,
            anti_alias: false,
        }
        .into(),
        GradientGeometry::Radial { centre, radius } => RadialGradient {
            fx: centre.0,
            fy: centre.1,
            fr: 0.0,
            cx: centre.0,
            cy: centre.1,
            cr: radius,
            transform: Transform::identity(),
            spread_method: SpreadMethod::Pad,
            stops,
            anti_alias: false,
        }
        .into(),
    };
    Fill {
        paint,
        opacity: NormalizedF32::ONE,
        rule: FillRule::default(),
    }
}
