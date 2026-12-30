//! Chart variants: scatter points on their x values, markers, tilted and one-category pies,
//! default series colours, missing and negative values, and charts without a plot box or a
//! legend record.

use super::*;
use crate::layout::fake::HalfEm;
use crate::model::ShapeGeometry;
use crate::style::Rgb;
use clarisworks::Spreadsheet;
use test_support::{chart, sheet, V};

fn doc() -> Document {
    let bytes = include_bytes!("../../../../clarisworks/tests/fixtures/hello.cwk");
    clarisworks::parse(bytes).unwrap()
}

/// What `chart_items` draws for `chart` over `sheet`, without the object frame.
fn drawn(chart: &Chart, sheet: &Spreadsheet) -> Vec<RenderItem> {
    let doc = doc();
    let frame = ChartFrame {
        doc: &doc,
        chart,
        origin: (0.0, 0.0),
        measure: &HalfEm,
        encoding: Encoding::MacRoman,
    };
    let kind = kind(chart.gallery).unwrap();
    let data = chart_data(chart, sheet, Encoding::MacRoman, kind == Kind::Scatter).unwrap();
    let mut items = plot_items(&frame, kind, &data);
    items.extend(title_items(&frame, &data.corner));
    items.extend(legend_items(&frame, &data, Swatch::Fill, kind == Kind::Pie));
    items
}

fn budget(projected: [V; 2], actual: [V; 2]) -> Spreadsheet {
    let [p1, p2] = projected;
    let [a1, a2] = actual;
    sheet(&[
        &[V::E, V::T("Projected"), V::T("Actual")],
        &[V::T("Income"), p1, a1],
        &[V::T("Expenses"), p2, a2],
    ])
}

fn shapes(items: &[RenderItem]) -> Vec<&crate::model::ShapeItem> {
    items
        .iter()
        .filter_map(|item| match item {
            RenderItem::Shape(shape) => Some(shape),
            _ => None,
        })
        .collect()
}

fn wedges(items: &[RenderItem]) -> usize {
    shapes(items)
        .iter()
        .filter(|s| matches!(s.geometry, ShapeGeometry::Polyline { closed: true, .. }))
        .count()
}

fn texts(items: &[RenderItem]) -> Vec<String> {
    items
        .iter()
        .filter_map(|item| match item {
            RenderItem::TextBlock(block) => Some(block.lines[0].segments[0].text.clone()),
            _ => None,
        })
        .collect()
}

#[test]
fn markers_are_crosses_dots_or_squares() {
    let marker = |shape| lines::marker((10.0, 10.0), 6.0, shape, Rgb::BLACK);
    let cross: Vec<ShapeGeometry> = shapes(&marker(1)).iter().map(|s| s.geometry.clone()).collect();
    assert_eq!(
        cross,
        [
            ShapeGeometry::Line {
                from: (7.0, 7.0),
                to: (13.0, 13.0)
            },
            ShapeGeometry::Line {
                from: (7.0, 13.0),
                to: (13.0, 7.0)
            },
        ]
    );
    let square = Rect {
        x: 7.0,
        y: 7.0,
        width: 6.0,
        height: 6.0,
    };
    assert_eq!(shapes(&marker(2))[0].geometry, ShapeGeometry::Oval(square));
    assert_eq!(shapes(&marker(5))[0].geometry, ShapeGeometry::Rectangle(square));
}

#[test]
fn a_scatter_chart_places_points_on_their_x_values_and_skips_points_without_one() {
    let points = sheet(&[
        &[V::T("X"), V::T("Y")],
        &[V::N(1.0), V::N(10.0)],
        &[V::N(4.0), V::N(30.0)],
        &[V::E, V::N(5.0)],
    ]);
    let items = drawn(&chart(11, [0, 0, 3, 1], false), &points);
    let dots: Vec<f32> = shapes(&items)
        .iter()
        .filter_map(|s| match s.geometry {
            ShapeGeometry::Oval(r) if r.y < 190.0 && r.x < 300.0 => Some(r.x + r.width / 2.0),
            _ => None,
        })
        .collect();
    assert_eq!(dots.len(), 2, "{dots:?}");
    // The plot starts at x = 50 with x value 0: x 4 lies four times as far from it as x 1.
    assert!(
        ((dots[1] - 50.0) / (dots[0] - 50.0) - 4.0).abs() < 0.01,
        "{dots:?}"
    );
    assert!(texts(&items).contains(&"4".to_string()), "x axis labels");
}

#[test]
fn a_tilted_pie_has_a_dark_side_band_and_leaves_out_empty_wedges() {
    let mut pie = chart(8, [0, 0, 2, 1], false);
    pie.three_d = true;
    let items = drawn(&pie, &budget([V::N(80.0), V::N(0.0)], [V::E, V::E]));
    let grey = Rgb {
        red: 0x55,
        green: 0x55,
        blue: 0x55,
    };
    assert!(shapes(&items)
        .iter()
        .any(|s| matches!(s.geometry, ShapeGeometry::Oval(_)) && s.fill == Some(grey)));
    assert_eq!(wedges(&items), 1);
    // One series: the legend names the categories.
    assert!(
        texts(&items).contains(&"Expenses".to_string()),
        "{:?}",
        texts(&items)
    );
}

#[test]
fn a_pie_of_one_category_has_a_wedge_per_series_and_nothing_positive_draws_none() {
    let one_row = drawn(
        &chart(8, [0, 0, 1, 2], false),
        &budget([V::N(80.0), V::E], [V::N(60.0), V::E]),
    );
    assert_eq!(wedges(&one_row), 2);
    let empty = drawn(
        &chart(8, [0, 0, 2, 1], false),
        &budget([V::N(-1.0), V::N(0.0)], [V::E, V::E]),
    );
    assert_eq!(wedges(&empty), 0);
}

#[test]
fn bars_without_series_records_take_default_colours_and_skip_missing_values() {
    let mut bars = chart(0, [0, 0, 2, 2], false);
    bars.series.clear();
    let items = drawn(&bars, &budget([V::N(80.0), V::N(20.0)], [V::N(60.0), V::E]));
    let fills: Vec<Rgb> = shapes(&items)
        .iter()
        .filter(|s| matches!(s.geometry, ShapeGeometry::Rectangle(r) if r.y > 40.0 && r.x < 300.0))
        .filter_map(|s| s.fill)
        .filter(|f| *f != Rgb::WHITE)
        .collect();
    assert_eq!(fills.len(), 3, "three values, one missing: {fills:?}");
    assert_ne!(fills[0], fills[1], "each series its own colour");
}

#[test]
fn stacked_negative_values_hang_below_the_zero_line() {
    let items = drawn(
        &chart(1, [0, 0, 2, 2], false),
        &budget([V::N(80.0), V::N(20.0)], [V::N(-20.0), V::N(10.0)]),
    );
    let bars: Vec<Rect> = shapes(&items)
        .iter()
        .filter_map(|s| match s.geometry {
            ShapeGeometry::Rectangle(r) if s.fill.is_some_and(|f| f != Rgb::WHITE) && r.x < 300.0 => Some(r),
            _ => None,
        })
        .collect();
    let (up, down) = (bars[0], bars[1]);
    assert!((down.y - (up.y + up.height)).abs() < 0.01, "{up:?} {down:?}");
}

#[test]
fn without_a_plot_box_or_a_legend_record_the_rest_is_still_drawn() {
    let mut bare = chart(0, [0, 0, 2, 2], false);
    bare.plot_box = None;
    bare.legend = None;
    let items = drawn(&bare, &budget([V::N(80.0), V::N(20.0)], [V::N(60.0), V::N(40.0)]));
    assert_eq!(texts(&items), ["Title"]);
}
