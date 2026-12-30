//! Pie charts: one wedge per value, clockwise from twelve o'clock, in the series colours
//! (`Investment Tracker`'s "% of Portfolio": five one-value series, red Flying D from the top
//! to the right). A chart whose series hold one value each draws a wedge per series; else
//! the first series' values make the wedges. 3D pies are tilted: drawn flattened to half
//! their width over a dark band for their side.

use super::bars::series_style;
use super::data::ChartData;
use super::paint::{plain, styled};
use crate::model::{Rect, RenderItem, ShapeGeometry};
use crate::style::Rgb;
use clarisworks::Chart;
use std::f32::consts::{FRAC_PI_2, TAU};

/// Arc points per full turn.
const ARC_STEPS: f32 = 120.0;

/// The values the wedges show, in order (wedge `i` takes series style `i`).
#[must_use]
pub fn wedge_values(data: &ChartData) -> Vec<f64> {
    if data.categories.len() == 1 && data.series.len() > 1 {
        data.series
            .iter()
            .map(|s| s.values.first().copied().flatten().unwrap_or(0.0))
            .collect()
    } else {
        data.series
            .first()
            .map(|s| s.values.iter().map(|v| v.unwrap_or(0.0)).collect())
            .unwrap_or_default()
    }
}

/// The wedges inside `area` (the plot area on the page).
#[must_use]
pub fn pie_items(chart: &Chart, area: Rect, data: &ChartData) -> Vec<RenderItem> {
    let values = wedge_values(data);
    let total: f64 = values.iter().filter(|v| **v > 0.0).sum();
    if total <= 0.0 {
        return Vec::new();
    }
    let radius_x = area
        .width
        .min(if chart.three_d { area.width } else { area.height })
        / 2.0;
    let radius_y = if chart.three_d {
        (radius_x / 2.0).min(area.height / 2.0)
    } else {
        radius_x
    };
    let centre = (area.x + area.width / 2.0, area.y + area.height / 2.0);
    let mut start = -FRAC_PI_2;
    let mut items = Vec::new();
    if chart.three_d {
        // The tilted pie's side shows as a dark band under it (`Investment Tracker`).
        let depth = radius_y / 4.0;
        let side = Rect {
            x: centre.0 - radius_x,
            y: centre.1 - radius_y + depth,
            width: radius_x * 2.0,
            height: radius_y * 2.0,
        };
        let grey = Rgb {
            red: 0x55,
            green: 0x55,
            blue: 0x55,
        };
        items.push(plain(
            ShapeGeometry::Oval(side),
            Some(grey),
            Some(Rgb::BLACK),
            1.0,
        ));
    }
    for (index, value) in values.iter().enumerate() {
        if *value <= 0.0 {
            continue;
        }
        // A share of the whole turn, in f32 page geometry.
        #[allow(clippy::cast_possible_truncation)]
        let sweep = (value / total) as f32 * TAU;
        let steps = (sweep / TAU * ARC_STEPS).ceil().max(1.0);
        let mut points = vec![centre];
        // `steps` is a small whole number.
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        for i in 0..=steps as usize {
            let angle = start + sweep * i as f32 / steps;
            points.push((
                centre.0 + radius_x * angle.cos(),
                centre.1 + radius_y * angle.sin(),
            ));
        }
        let wedge = ShapeGeometry::Polyline { points, closed: true };
        items.extend(styled(wedge, &series_style(chart, index)));
        start += sweep;
    }
    items
}
