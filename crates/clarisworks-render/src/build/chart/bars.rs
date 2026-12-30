//! Bars of bar, stacked bar and pictogram charts, and the series styles they share with the
//! other chart types. A category's bars stand side by side or (stacked) on top of each
//! other, centred on it; 3D bars get a top and a side face of the same paint, their front
//! lowered by their depth so the back edge meets the value's grid line (`Annual Report`).
//! Pictograms are drawn as bars: the pictures they stack are not decoded.

use super::axes::Plot;
use super::data::ChartData;
use super::paint::{plain, styled};
use crate::model::{Rect, RenderItem, ShapeGeometry};
use crate::style::Rgb;
use clarisworks::{Chart, Generation, GraphicStyle};

/// The gap between categories, in bar slots: a category of n bars is n + 0.4 slots wide
/// (`Olympic Project`, `Annual Report`: one bar takes 70 %; `Memo 1`: two take 83 %).
const GAP: f32 = 0.4;
/// Depth of a 3D bar as a share of its slot (`Memo 1` about 4 points, `Lease vs Purchase`
/// about 10).
const DEPTH: f32 = 0.2;
/// How far a bar's shadow falls right of and below its back (`Lease vs Purchase`).
const SHADOW: f32 = 3.0;
const SHADOW_GREY: Rgb = Rgb {
    red: 0x55,
    green: 0x55,
    blue: 0x55,
};

/// The depth of 3D bars in a plot `width` wide.
#[must_use]
pub fn bar_depth(width: f32, categories: usize, series: usize, stacked: bool) -> f32 {
    let bars = if stacked { 1 } else { series.max(1) };
    slot(width / categories.max(1) as f32, bars) * DEPTH
}

/// The width a bar and its depth take in a category `width` wide holding `bars` bars.
fn slot(width: f32, bars: usize) -> f32 {
    width / (bars as f32 + GAP)
}
/// Series colours of a new chart (the records `Home Budget` stores for ten series).
const DEFAULT_COLOURS: [u8; 10] = [0x2a, 0x09, 0x04, 0x41, 0x03, 0xf5, 0x54, 0x0b, 0x72, 0x01];

/// The line and fill style of series `index`: its record, else a default colour.
#[must_use]
pub fn series_style(chart: &Chart, index: usize) -> GraphicStyle {
    if let Some(record) = chart.series.get(index) {
        return record.style.clone();
    }
    let colour = DEFAULT_COLOURS[index % DEFAULT_COLOURS.len()];
    let mut style = chart
        .legend
        .as_ref()
        .map_or_else(|| chart.title_style.clone(), |r| r.style.clone());
    style.fill_color_index = colour;
    style.fill_color = clarisworks::palette_color(Generation::ClarisWorks5, colour);
    (style.fill_pattern, style.line_pattern) = (2, 2);
    style
}

/// The bars of every series.
#[must_use]
pub fn bar_items(chart: &Chart, plot: &Plot, data: &ChartData, stacked: bool) -> Vec<RenderItem> {
    let count = if stacked { 1 } else { data.series.len().max(1) };
    let group = slot(plot.category_width(), count) * count as f32;
    let width = (group / count as f32 - plot.depth).max(1.0);
    let mut items = Vec::new();
    for category in 0..plot.categories {
        let left = plot.x(category, None) - group / 2.0;
        let (mut up, mut down) = (plot.base(), plot.base());
        for (index, series) in data.series.iter().enumerate() {
            let Some(value) = series.values.get(category).copied().flatten() else {
                continue;
            };
            let (from, to) = if !stacked {
                (plot.base(), value)
            } else if value >= 0.0 {
                up += value;
                (up - value, up)
            } else {
                down += value;
                (down - value, down)
            };
            let slot = if stacked { 0 } else { index };
            let x = left + (width + plot.depth) * slot as f32;
            let (y0, y1) = (plot.y(from), plot.y(to));
            // The values are read on the back wall: a 3D bar's front stands `depth` lower.
            let rect = Rect {
                x,
                y: y0.min(y1) + plot.depth,
                width,
                height: (y0 - y1).abs(),
            };
            if chart.bar_shadow {
                let shadow = Rect {
                    x: rect.x + plot.depth + SHADOW,
                    y: rect.y - plot.depth + SHADOW,
                    ..rect
                };
                items.push(plain(
                    ShapeGeometry::Rectangle(shadow),
                    Some(SHADOW_GREY),
                    None,
                    0.0,
                ));
            }
            items.extend(bar(rect, plot.depth, &series_style(chart, index)));
        }
    }
    items
}

/// One bar: its front, and with depth its side and top faces.
fn bar(rect: Rect, depth: f32, style: &GraphicStyle) -> Vec<RenderItem> {
    let front = styled(ShapeGeometry::Rectangle(rect), style);
    if depth <= 0.0 {
        return front.into_iter().collect();
    }
    let (left, right, top, bottom) = (rect.x, rect.x + rect.width, rect.y, rect.y + rect.height);
    let face = |points: Vec<(f32, f32)>| styled(ShapeGeometry::Polyline { points, closed: true }, style);
    let side = face(vec![
        (right, top),
        (right + depth, top - depth),
        (right + depth, bottom - depth),
        (right, bottom),
    ]);
    let lid = face(vec![
        (left, top),
        (left + depth, top - depth),
        (right + depth, top - depth),
        (right, top),
    ]);
    [side, lid, front].into_iter().flatten().collect()
}
