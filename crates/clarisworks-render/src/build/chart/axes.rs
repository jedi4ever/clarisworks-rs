//! The plot area of bar, line and scatter charts: its geometry, grid lines, axis lines,
//! tick marks, value and category labels and axis titles, placed as AppleWorks 6 printed
//! them (`Olympic Project`, `Memo 1`: value labels end 7 points left of the plot with their
//! baseline 3 points under their grid line; category labels 12 points under the plot, 18 with
//! depth; the category axis title 12 points under those; the value axis title one letter per
//! line, centred on the plot, 7 points left of the labels).

use super::data::ChartData;
use super::paint::{line, styled, Align, ChartFrame};
use super::scale::{value_label, Scale};
use crate::model::{Rect, RenderItem, ShapeGeometry};

const TICK: f32 = 4.0;
const LABEL_GAP: f32 = 7.0;
/// The axis flag that shows its title.
const SHOW_TITLE: u16 = 0x02;

/// The axis title when the axis shows it.
fn axis_title(frame: &ChartFrame, axis: &clarisworks::ChartAxis) -> String {
    if axis.flags & SHOW_TITLE == 0 {
        return String::new();
    }
    frame.encoding.decode(&axis.title)
}

/// Where values and categories go in the plot area.
pub struct Plot {
    /// The plot area on the page (the back wall of a 3D chart: its front is `depth` lower
    /// and to the left).
    pub rect: Rect,
    /// Depth of a 3D chart (0 when flat).
    pub depth: f32,
    /// The value axis.
    pub scale: Scale,
    /// The x axis of a scatter chart.
    pub x_scale: Option<Scale>,
    /// How many categories share the width.
    pub categories: usize,
}

impl Plot {
    /// The page y of `value`.
    #[must_use]
    pub fn y(&self, value: f64) -> f32 {
        self.scale
            .position(value, self.rect.y + self.rect.height, self.rect.y)
    }

    /// The page x of an x value (scatter charts) or of a category's middle.
    #[must_use]
    pub fn x(&self, category: usize, x_value: Option<f64>) -> f32 {
        match (self.x_scale, x_value) {
            (Some(scale), Some(value)) => scale.position(value, self.rect.x, self.rect.x + self.rect.width),
            _ => self.rect.x + self.category_width() * (category as f32 + 0.5),
        }
    }

    /// The width each category gets.
    #[must_use]
    pub fn category_width(&self) -> f32 {
        self.rect.width / self.categories.max(1) as f32
    }

    /// The value bars grow from: zero when the axis spans it, else its nearer end.
    #[must_use]
    pub fn base(&self) -> f64 {
        0f64.clamp(self.scale.min, self.scale.max)
    }
}

/// Grid lines on the plot's back wall and, with depth, the floor in front of it (drawn under
/// the data).
#[must_use]
pub fn grid_items(frame: &ChartFrame, plot: &Plot) -> Vec<RenderItem> {
    let r = plot.rect;
    let d = plot.depth;
    let mut grid_style = frame.chart.y_axis.style.clone();
    grid_style.fill_pattern = 1;
    let mut items: Vec<RenderItem> = plot
        .scale
        .ticks()
        .into_iter()
        .filter_map(|value| {
            let y = plot.y(value);
            let from = (r.x, y);
            styled(
                ShapeGeometry::Line {
                    from,
                    to: (r.x + r.width, y),
                },
                &grid_style,
            )
        })
        .collect();
    if d > 0.0 {
        let base = plot.y(plot.base());
        let (right, front) = (r.x + r.width, base + d);
        let floor = vec![(r.x - d, front), (r.x, base), (right, base), (right - d, front)];
        items.push(super::paint::plain(
            ShapeGeometry::Polyline {
                points: floor,
                closed: true,
            },
            Some(crate::style::Rgb::WHITE),
            Some(crate::style::Rgb::BLACK),
            1.0,
        ));
    }
    items
}

/// Axis lines and tick marks (drawn over the data).
#[must_use]
pub fn axis_items(plot: &Plot) -> Vec<RenderItem> {
    let r = plot.rect;
    let bottom = r.y + r.height;
    let base = plot.y(plot.base());
    let mut items = vec![
        line((r.x, r.y), (r.x, bottom)),
        line((r.x, base), (r.x + r.width, base)),
    ];
    items.extend(
        plot.scale
            .ticks()
            .into_iter()
            .map(|v| line((r.x - TICK, plot.y(v)), (r.x, plot.y(v)))),
    );
    let ticks: Vec<f32> = match plot.x_scale {
        Some(scale) => scale.ticks().into_iter().map(|v| plot.x(0, Some(v))).collect(),
        None => (0..=plot.categories)
            .map(|i| r.x + plot.category_width() * i as f32)
            .collect(),
    };
    items.extend(ticks.into_iter().map(|x| line((x, base), (x, base + TICK))));
    items
}

/// Value labels (top down), axis titles and category labels, in the order AppleWorks prints
/// them.
#[must_use]
pub fn label_items(frame: &ChartFrame, plot: &Plot, data: &ChartData) -> Vec<RenderItem> {
    let chart = frame.chart;
    let r = plot.rect;
    let bottom = r.y + r.height;
    let y_style = frame.text_style(&chart.y_axis.text);
    let x_style = frame.text_style(&chart.x_axis.text);
    let mut items = Vec::new();
    let mut widest: f32 = 0.0;
    for value in plot.scale.ticks().into_iter().rev() {
        let text = value_label(value, data.value_format, frame.encoding);
        widest = widest.max(frame.width(&text, &y_style));
        let baseline = plot.y(value) + y_style.size / 3.0;
        items.push(frame.text(&text, &y_style, r.x - LABEL_GAP, baseline, Align::Right));
    }
    let title = axis_title(frame, &chart.y_axis);
    let letters: Vec<char> = title.chars().collect();
    let line_height = y_style.size + 1.0;
    let first = r.y + r.height / 2.0 - line_height * letters.len() as f32 / 2.0 + line_height;
    let title_x = r.x - LABEL_GAP - widest - LABEL_GAP;
    for (i, letter) in letters.iter().enumerate().filter(|(_, c)| !c.is_whitespace()) {
        let baseline = first + line_height * i as f32;
        items.push(frame.text(&letter.to_string(), &y_style, title_x, baseline, Align::Centre));
    }
    let label_baseline = bottom + x_style.size + 3.0 + plot.depth * 1.5;
    let x_title = axis_title(frame, &chart.x_axis);
    if !x_title.is_empty() {
        let baseline = label_baseline + x_style.size + 3.0;
        items.push(frame.text(&x_title, &x_style, r.x + r.width / 2.0, baseline, Align::Centre));
    }
    match plot.x_scale {
        Some(scale) => {
            for value in scale.ticks() {
                let text = value_label(value, data.x_format, frame.encoding);
                let x = plot.x(0, Some(value));
                items.push(frame.text(&text, &x_style, x, label_baseline, Align::Centre));
            }
        }
        None => {
            for (i, label) in data.categories.iter().enumerate().filter(|(_, l)| !l.is_empty()) {
                items.push(frame.text(label, &x_style, plot.x(i, None), label_baseline, Align::Centre));
            }
        }
    }
    items
}
