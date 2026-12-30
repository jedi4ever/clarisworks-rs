//! Charts as AppleWorks prints them: the chart object's own rectangle (its stored fill and
//! border), then the plot from the charted cells (bars, stacked bars, pictograms as bars,
//! lines, X-Y scatter, pies) with its grid, axes and labels, then the title and the legend
//! (`docs/format/charts.md`, ADR 0051). The same items reach every writer (PDF, HTML, SVG).
//! A gallery code that is not confirmed draws the frame and title only.

// Counts of categories, bars, ticks and arc steps are small (the range is capped at 10,000
// cells, ticks at 100), so their float conversions are exact.
#![allow(clippy::cast_precision_loss)]

mod axes;
mod bars;
mod boxes;
mod data;
mod lines;
mod paint;
mod pie;
mod scale;
#[cfg(test)]
mod test_support;

use super::shapes::shape_item;
use crate::layout::TextMeasure;
use crate::model::{Rect, RenderItem};
use axes::{axis_items, grid_items, label_items, Plot};
use boxes::{legend_items, title_items, Swatch};
use clarisworks::{Chart, Document, Encoding, ObjectKind, PlacedObject};
use data::{chart_data, ChartData};
pub use paint::ChartFrame;

/// What a gallery code draws.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Bars,
    Stacked,
    Line,
    Scatter,
    Pie,
}

fn kind(gallery: i16) -> Option<Kind> {
    match gallery {
        0 | 2 => Some(Kind::Bars),
        1 => Some(Kind::Stacked),
        4 => Some(Kind::Line),
        8 => Some(Kind::Pie),
        11 => Some(Kind::Scatter),
        _ => None,
    }
}

/// The chart's frame, plot, title and legend; empty for other objects.
#[must_use]
pub fn chart_items(
    doc: &Document,
    placed: &PlacedObject,
    encoding: Encoding,
    measure: &dyn TextMeasure,
) -> Vec<RenderItem> {
    let ObjectKind::Chart(chart) = &placed.object.kind else {
        return Vec::new();
    };
    let mut frame = placed.clone();
    frame.object.kind = ObjectKind::Rectangle;
    let mut items: Vec<RenderItem> = shape_item(doc, &frame).into_iter().collect();
    let Some(chart) = chart.as_deref() else {
        return items;
    };
    let frame = ChartFrame {
        doc,
        chart,
        origin: (placed.bounds.left, placed.bounds.top),
        measure,
        encoding,
    };
    let kind = kind(chart.gallery);
    let sheet = doc
        .spreadsheets
        .iter()
        .find(|s| u32::from(s.zone_id) == chart.sheet_zone);
    let data = kind
        .zip(sheet)
        .and_then(|(kind, sheet)| chart_data(chart, sheet, encoding, kind == Kind::Scatter));
    if let (Some(kind), Some(data)) = (kind, &data) {
        items.extend(plot_items(&frame, kind, data));
    }
    items.extend(title_items(
        &frame,
        data.as_ref().map_or("", |d| d.corner.as_str()),
    ));
    if let (Some(kind), Some(data)) = (kind, &data) {
        let swatch = if matches!(kind, Kind::Line | Kind::Scatter) {
            Swatch::Marker
        } else {
            Swatch::Fill
        };
        items.extend(legend_items(&frame, data, swatch, kind == Kind::Pie));
    }
    items
}

/// The plot of `kind`: data shapes, grid, axes and labels.
fn plot_items(frame: &ChartFrame, kind: Kind, data: &ChartData) -> Vec<RenderItem> {
    let chart = frame.chart;
    let Some(area) = chart.plot_box.map(|b| frame.rect(b)) else {
        return Vec::new();
    };
    if kind == Kind::Pie {
        return pie::pie_items(chart, area, data);
    }
    let plot = plot(chart, kind, area, data);
    let mut items = grid_items(frame, &plot);
    items.extend(match kind {
        Kind::Bars | Kind::Stacked => bars::bar_items(chart, &plot, data, kind == Kind::Stacked),
        _ => lines::line_items(chart, &plot, data, kind == Kind::Line),
    });
    items.extend(axis_items(&plot));
    items.extend(label_items(frame, &plot, data));
    items
}

/// The plot geometry: scales from the values (stacked bars: their sums) and the axes.
fn plot(chart: &Chart, kind: Kind, area: Rect, data: &ChartData) -> Plot {
    let categories = data.series.iter().map(|s| s.values.len()).max().unwrap_or(0);
    let values = |s: &data::Series| s.values.iter().flatten().copied().collect::<Vec<f64>>();
    let mut all: Vec<f64> = data.series.iter().flat_map(values).collect();
    if kind == Kind::Stacked {
        all = (0..categories)
            .flat_map(|c| {
                let column = data
                    .series
                    .iter()
                    .filter_map(move |s| s.values.get(c).copied().flatten());
                let (up, down): (Vec<f64>, Vec<f64>) = column.partition(|v| *v >= 0.0);
                [up.iter().sum::<f64>(), down.iter().sum::<f64>()]
            })
            .collect();
    }
    let range = |v: &[f64]| {
        (
            v.iter().copied().fold(0.0, f64::min),
            v.iter().copied().fold(0.0, f64::max),
        )
    };
    let (low, high) = range(&all);
    let x_values: Vec<f64> = data
        .series
        .iter()
        .flat_map(|s| s.x.iter().flatten().copied())
        .collect();
    let depth = if chart.three_d && matches!(kind, Kind::Bars | Kind::Stacked) {
        bars::bar_depth(area.width, categories, data.series.len(), kind == Kind::Stacked)
    } else {
        0.0
    };
    let (x_low, x_high) = range(&x_values);
    Plot {
        rect: area,
        depth,
        scale: scale::axis_scale(&chart.y_axis, low, high),
        x_scale: (kind == Kind::Scatter).then(|| scale::axis_scale(&chart.x_axis, x_low, x_high)),
        categories,
    }
}

#[cfg(test)]
#[path = "mod_test.rs"]
mod tests;

#[cfg(test)]
#[path = "variants_test.rs"]
mod variants_tests;
