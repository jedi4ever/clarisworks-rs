use super::*;
use crate::layout::fake::HalfEm;
use crate::model::ShapeGeometry;
use test_support::{chart, sheet, V};

fn doc() -> Document {
    let bytes = include_bytes!("../../../../clarisworks/tests/fixtures/hello.cwk");
    clarisworks::parse(bytes).unwrap()
}

fn items(chart: &Chart) -> Vec<RenderItem> {
    let sheet = sheet(&[
        &[V::E, V::T("Projected"), V::T("Actual")],
        &[V::T("Income"), V::N(80.0), V::N(60.0)],
        &[V::T("Expenses"), V::N(20.0), V::N(40.0)],
    ]);
    let doc = doc();
    let frame = ChartFrame {
        doc: &doc,
        chart,
        origin: (0.0, 0.0),
        measure: &HalfEm,
        encoding: Encoding::MacRoman,
    };
    let kind = kind(chart.gallery).unwrap();
    let data = chart_data(chart, &sheet, Encoding::MacRoman, kind == Kind::Scatter).unwrap();
    let mut items = plot_items(&frame, kind, &data);
    items.extend(title_items(&frame, &data.corner));
    items.extend(legend_items(&frame, &data, Swatch::Fill, kind == Kind::Pie));
    items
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

fn filled_rects(items: &[RenderItem]) -> Vec<Rect> {
    items
        .iter()
        .filter_map(|item| match item {
            RenderItem::Shape(shape) => match shape.geometry {
                ShapeGeometry::Rectangle(rect)
                    if shape.fill.is_some_and(|f| f != crate::style::Rgb::WHITE) =>
                {
                    Some(rect)
                }
                _ => None,
            },
            _ => None,
        })
        .collect()
}

#[test]
fn a_bar_chart_draws_a_bar_per_value_with_its_labels() {
    let items = items(&chart(0, [0, 0, 2, 2], false));
    // Plot (50, 40)–(300, 190), scale 0–100: 80 is 120 points high.
    let bars = filled_rects(&items);
    assert_eq!(bars.len(), 4 + 2, "four bars and two legend swatches");
    assert!((bars[0].height - 120.0).abs() < 0.01 && (bars[0].y + bars[0].height - 190.0).abs() < 0.01);
    let words = texts(&items);
    let expected = ["100", "0", "Income", "Expenses", "Title", "Projected", "Actual"];
    assert!(
        expected.iter().all(|w| words.contains(&(*w).to_string())),
        "{words:?}"
    );
    let first = |w: &str| words.iter().position(|t| t == w).unwrap();
    assert!(
        first("100") < first("0")
            && first("0") < first("Income")
            && first("Income") < first("Title")
            && first("Title") < first("Actual")
    );
}

#[test]
fn stacked_bars_sit_on_each_other() {
    let items = items(&chart(1, [0, 0, 2, 2], false));
    let bars = filled_rects(&items);
    // Income: 80 then 60 on top, 140 of a 0–100 saved scale is cut at the plot's top.
    assert!((bars[0].y - bars[1].y - bars[1].height).abs() < 0.01);
}

#[test]
fn a_pie_draws_a_wedge_per_value_and_a_line_chart_a_line_per_series() {
    let polygons = |items: &[RenderItem], closed: bool| {
        items
            .iter()
            .filter(|item| matches!(item, RenderItem::Shape(s) if matches!(&s.geometry, ShapeGeometry::Polyline { closed: c, .. } if *c == closed)))
            .count()
    };
    assert_eq!(polygons(&items(&chart(8, [0, 0, 2, 2], false)), true), 2);
    let lines = items(&chart(4, [0, 0, 2, 2], false));
    assert_eq!(polygons(&lines, false), 2);
}

#[test]
fn unconfirmed_gallery_codes_draw_no_plot() {
    assert_eq!(kind(3), None);
    assert_eq!(kind(11), Some(Kind::Scatter));
}
