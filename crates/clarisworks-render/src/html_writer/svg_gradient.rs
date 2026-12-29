//! Gradient fills as SVG `<linearGradient>` / `<radialGradient>` definitions in page
//! coordinates. The id is derived from the gradient itself, so equal gradients share one.

use super::escape::num;
use super::text::hex_color;
use crate::model::{GradientFill, GradientGeometry};
use std::collections::hash_map::DefaultHasher;
use std::fmt::Write;
use std::hash::{Hash, Hasher};

/// `(id, <defs>…</defs>)` for one gradient.
#[must_use]
pub fn gradient_definition(gradient: &GradientFill) -> (String, String) {
    let mut stops = String::new();
    for (offset, color) in &gradient.stops {
        let _ = write!(
            stops,
            "<stop offset=\"{}\" stop-color=\"{}\"/>",
            num(offset.clamp(0.0, 1.0)),
            hex_color(*color)
        );
    }
    let (tag, geometry) = match gradient.geometry {
        GradientGeometry::Linear { from, to } => (
            "linearGradient",
            format!(
                "x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\"",
                num(from.0),
                num(from.1),
                num(to.0),
                num(to.1)
            ),
        ),
        GradientGeometry::Radial { centre, radius } => (
            "radialGradient",
            format!(
                "cx=\"{}\" cy=\"{}\" r=\"{}\"",
                num(centre.0),
                num(centre.1),
                num(radius)
            ),
        ),
    };
    let body = format!("{geometry} gradientUnits=\"userSpaceOnUse\">{stops}");
    let mut hasher = DefaultHasher::new();
    body.hash(&mut hasher);
    let id = format!("g{:016x}", hasher.finish());
    let defs = format!("<defs><{tag} id=\"{id}\" {body}</{tag}></defs>");
    (id, defs)
}
