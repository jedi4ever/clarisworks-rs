//! Line and X-Y scatter charts: each series' points joined by a line in its line colour
//! (line charts only), with a marker on every point (`Function Lesson`: red dots joined by a
//! red line; `Lab Report`: red crosses). Marker shape and size come from the series record.

use super::axes::Plot;
use super::bars::series_style;
use super::data::ChartData;
use super::paint::plain;
use crate::build::shapes::pdf_rgb;
use crate::model::{Rect, RenderItem, ShapeGeometry};
use crate::style::Rgb;
use clarisworks::Chart;

/// Marker size when the record stores none.
const MARKER: f32 = 6.0;

/// The lines and markers of every series.
#[must_use]
pub fn line_items(chart: &Chart, plot: &Plot, data: &ChartData, joined: bool) -> Vec<RenderItem> {
    let mut items = Vec::new();
    for (index, series) in data.series.iter().enumerate() {
        let colour = series_colour(chart, index);
        let points: Vec<(f32, f32)> = series
            .values
            .iter()
            .enumerate()
            .filter_map(|(i, value)| {
                let x_value = series.x.get(i).copied().flatten();
                if plot.x_scale.is_some() && x_value.is_none() {
                    return None;
                }
                Some((plot.x(i, x_value), plot.y((*value)?)))
            })
            .collect();
        if joined && points.len() > 1 {
            let path = ShapeGeometry::Polyline {
                points: points.clone(),
                closed: false,
            };
            items.push(plain(path, None, Some(colour), 1.0));
        }
        let record = chart.series.get(index);
        let size = record
            .map_or(MARKER, |r| f32::from(r.marker_size))
            .clamp(2.0, 20.0);
        let shape = record.map_or(2, |r| r.marker);
        for point in points {
            items.extend(marker(point, size, shape, colour));
        }
    }
    items
}

/// A series' line colour (black when it has none).
#[must_use]
pub fn series_colour(chart: &Chart, index: usize) -> Rgb {
    series_style(chart, index).line_color.map_or(Rgb::BLACK, pdf_rgb)
}

/// A marker of `size` points centred on `at`: 1 a cross, 2 a dot, others a square.
#[must_use]
pub fn marker(at: (f32, f32), size: f32, shape: u8, colour: Rgb) -> Vec<RenderItem> {
    let half = size / 2.0;
    let (x, y) = at;
    let rect = Rect {
        x: x - half,
        y: y - half,
        width: size,
        height: size,
    };
    match shape {
        1 => vec![
            plain(
                ShapeGeometry::Line {
                    from: (x - half, y - half),
                    to: (x + half, y + half),
                },
                None,
                Some(colour),
                1.5,
            ),
            plain(
                ShapeGeometry::Line {
                    from: (x - half, y + half),
                    to: (x + half, y - half),
                },
                None,
                Some(colour),
                1.5,
            ),
        ],
        2 => vec![plain(ShapeGeometry::Oval(rect), Some(colour), Some(colour), 1.0)],
        _ => vec![plain(
            ShapeGeometry::Rectangle(rect),
            Some(colour),
            Some(colour),
            1.0,
        )],
    }
}
