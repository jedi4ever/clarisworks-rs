//! The chart's title and legend boxes. Both are painted with their stored line and fill (a
//! 2-point black shadow when the chart says so: `Memo 1`, `Mortgage Analyzer`). The title is
//! centred in its box (`Olympic Project`, `Memo 1`). Legend entries run down the box 17
//! points apart, a 10-point swatch 8 points in and the name 21 points in (`Olympic Project`,
//! `Memo 1`); a box too low for that lists them side by side (`Mortgage Analyzer`).

use super::bars::series_style;
use super::data::ChartData;
use super::lines::{marker, series_colour};
use super::paint::{plain, styled, Align, ChartFrame};
use super::pie::wedge_values;
use crate::model::{Rect, RenderItem, ShapeGeometry};
use crate::style::Rgb;
use clarisworks::GraphicStyle;

const SHADOW: f32 = 2.0;
const ENTRY: f32 = 17.0;
const SWATCH: f32 = 10.0;

/// How the legend shows a series.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Swatch {
    /// A box painted like the series' bars or wedges.
    Fill,
    /// The series' marker.
    Marker,
}

/// The box at `rect` with its shadow and stored style.
fn boxed(frame: &ChartFrame, rect: Rect, style: &GraphicStyle) -> Vec<RenderItem> {
    let mut items = Vec::new();
    if frame.chart.box_shadow {
        let shadow = Rect {
            x: rect.x + SHADOW,
            y: rect.y + SHADOW,
            ..rect
        };
        items.push(plain(
            ShapeGeometry::Rectangle(shadow),
            Some(Rgb::BLACK),
            None,
            0.0,
        ));
    }
    items.extend(styled(ShapeGeometry::Rectangle(rect), style));
    items
}

/// The title box and its text: the stored title, else `corner` (the range's top-left
/// label); empty without a title or a box.
#[must_use]
pub fn title_items(frame: &ChartFrame, corner: &str) -> Vec<RenderItem> {
    let chart = frame.chart;
    let title = if chart.title.is_empty() {
        corner.to_string()
    } else {
        frame.encoding.decode(&chart.title)
    };
    let (Some(stored), false) = (chart.title_box, title.is_empty()) else {
        return Vec::new();
    };
    let rect = frame.rect(stored);
    let mut items = boxed(frame, rect, &chart.title_style);
    let style = frame.text_style(&chart.title_text);
    let baseline = rect.y + (rect.height - style.size) / 2.0 + style.size * 0.85;
    items.push(frame.text(&title, &style, rect.x + rect.width / 2.0, baseline, Align::Centre));
    items
}

/// The legend: its box, a swatch and a name per series (per wedge of a pie).
#[must_use]
pub fn legend_items(frame: &ChartFrame, data: &ChartData, swatch: Swatch, pie: bool) -> Vec<RenderItem> {
    let chart = frame.chart;
    let (Some(stored), true) = (chart.legend_box, chart.legend_shown) else {
        return Vec::new();
    };
    let rect = frame.rect(stored);
    let names: Vec<&str> = if pie && data.series.len() == 1 {
        data.categories
            .iter()
            .map(String::as_str)
            .take(wedge_values(data).len())
            .collect()
    } else {
        data.series.iter().map(|s| s.name.as_str()).collect()
    };
    let Some(record) = chart.legend.as_ref() else {
        return Vec::new();
    };
    let mut items = boxed(frame, rect, &record.style);
    let style = frame.text_style(&record.text);
    let down = rect.height >= ENTRY * names.len() as f32;
    let (mut x, mut baseline) = (rect.x + 8.0, rect.y + ENTRY);
    if !down {
        baseline = rect.y + rect.height / 2.0 + style.size / 3.0;
    }
    for (index, name) in names.iter().enumerate() {
        let square = Rect {
            x,
            y: baseline - SWATCH + 1.0,
            width: SWATCH,
            height: SWATCH,
        };
        items.extend(match swatch {
            Swatch::Fill => styled(ShapeGeometry::Rectangle(square), &series_style(chart, index))
                .into_iter()
                .collect::<Vec<_>>(),
            Swatch::Marker => {
                let centre = (square.x + SWATCH / 2.0, square.y + SWATCH / 2.0);
                let shape = chart.series.get(index).map_or(2, |r| r.marker);
                // A framed marker (`Function Lesson`, `Lab Report`).
                let frame = plain(ShapeGeometry::Rectangle(square), None, Some(Rgb::BLACK), 1.0);
                let mut swatch = vec![frame];
                swatch.extend(marker(centre, SWATCH * 0.6, shape, series_colour(chart, index)));
                swatch
            }
        });
        items.push(frame.text(name, &style, x + SWATCH + 3.0, baseline, Align::Left));
        if down {
            baseline += ENTRY;
        } else {
            x += SWATCH + 3.0 + frame.width(name, &style) + 10.0;
        }
    }
    items
}
