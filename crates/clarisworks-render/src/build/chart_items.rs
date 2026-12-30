//! Charts as AppleWorks's print frames them: the chart object's own rectangle (its stored
//! fill and border) and, when it has one, its title in the title box the chart stores. The
//! plot itself (bars, lines, wedges, axes, legend) is not drawn yet: the chart blocks name
//! the charted cells and the gallery, but how series and labels are taken from the range,
//! the axis scale and the series colours are not decoded (`docs/format/charts.md`).

use super::shapes::shape_item;
use super::table_cells::cell_paragraph;
use super::table_fills::fill_item;
use super::table_grid::GridCell;
use crate::layout::{lay_out_block, TextMeasure};
use crate::model::{Rect, RenderItem, ShapeGeometry, ShapeItem};
use crate::style::{FontFamily, Rgb, TextStyle};
use clarisworks::{Document, Encoding, ObjectKind, PlacedObject};

/// Title text size (emulator prints: AppleWorks's chart titles print in 9-point Helvetica).
const TITLE_SIZE: f32 = 9.0;
/// Where the title text starts inside its box (emulator prints: 4 points in, the baseline
/// 12–13 points down).
const TITLE_INSET: (f32, f32) = (4.0, 4.0);
const BLACK: Rgb = Rgb {
    red: 0,
    green: 0,
    blue: 0,
};

/// The chart's frame and title; empty for other objects.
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
    let (Some(title_box), false) = (chart.title_box, chart.title.is_empty()) else {
        return items;
    };
    let (x, y) = (placed.bounds.left, placed.bounds.top);
    let rect = Rect {
        x: x + title_box.left,
        y: y + title_box.top,
        width: title_box.width(),
        height: title_box.height(),
    };
    items.push(fill_item(rect.x, rect.y, rect.width, rect.height, Rgb::WHITE));
    items.push(RenderItem::Shape(ShapeItem {
        geometry: ShapeGeometry::Rectangle(rect),
        fill: None,
        stroke: Some(BLACK),
        stroke_width: 1.0,
        gradient: None,
        fill_pattern: None,
        stroke_pattern: None,
        rotation: None,
    }));
    let title = GridCell {
        text: encoding.decode(&chart.title),
        style: Some(TextStyle {
            family: FontFamily::Sans,
            size: TITLE_SIZE,
            ..TextStyle::default()
        }),
        ..GridCell::default()
    };
    let room = Rect {
        x: rect.x + TITLE_INSET.0,
        y: rect.y + TITLE_INSET.1,
        width: (rect.width - TITLE_INSET.0).max(1.0),
        height: rect.height.max(TITLE_SIZE * 2.0),
    };
    items.push(RenderItem::TextBlock(lay_out_block(
        room,
        &[cell_paragraph(&title)],
        measure,
    )));
    items
}
