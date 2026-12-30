use super::*;
use crate::build::chart::test_support::{chart, sheet, V};

#[test]
fn columns_are_series_named_by_the_first_row_and_labelled_by_the_first_column() {
    let sheet = sheet(&[
        &[V::E, V::T("Projected"), V::T("Actual")],
        &[V::T("Income"), V::N(113.0), V::N(106.0)],
        &[V::T("Expenses"), V::N(23.0), V::N(17.0)],
    ]);
    let data = chart_data(&chart(0, [0, 0, 2, 2], false), &sheet, Encoding::MacRoman, false).unwrap();
    assert_eq!(data.categories, ["Income", "Expenses"]);
    let names: Vec<_> = data.series.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(names, ["Projected", "Actual"]);
    assert_eq!(data.series[1].values, [Some(106.0), Some(17.0)]);
    assert!(data.value_format.is_some());
    assert_eq!(data.corner, "");
}

#[test]
fn the_corner_cell_is_kept_when_both_lines_label() {
    let sheet = sheet(&[&[V::T("Revenue"), V::T("Qtr 1")], &[V::T("East"), V::N(156.0)]]);
    let data = chart_data(&chart(1, [0, 0, 1, 1], true), &sheet, Encoding::MacRoman, false).unwrap();
    assert_eq!(
        (data.corner.as_str(), data.categories[0].as_str()),
        ("Revenue", "Qtr 1")
    );
}

#[test]
fn rows_are_series_when_the_chart_says_so() {
    let sheet = sheet(&[
        &[V::T("Flying D"), V::N(0.15)],
        &[V::T("Apple Stock"), V::N(-0.05)],
    ]);
    let data = chart_data(&chart(0, [0, 0, 1, 1], true), &sheet, Encoding::MacRoman, false).unwrap();
    assert_eq!(data.categories, [""]);
    assert_eq!(data.series.len(), 2);
    assert_eq!(
        (data.series[1].name.as_str(), &data.series[1].values),
        ("Apple Stock", &vec![Some(-0.05)])
    );
}

#[test]
fn a_numeric_first_line_holds_values_unless_the_chart_makes_it_labels() {
    let sheet = sheet(&[&[V::N(1995.0), V::N(1996.0)], &[V::N(2668.0), V::N(3858.0)]]);
    let mut chart = chart(2, [0, 0, 1, 1], true);
    let data = chart_data(&chart, &sheet, Encoding::MacRoman, false).unwrap();
    assert_eq!((data.series.len(), data.categories.len()), (2, 2));
    chart.first_row_labels = true;
    let data = chart_data(&chart, &sheet, Encoding::MacRoman, false).unwrap();
    assert_eq!(data.categories, ["1995", "1996"]);
    assert_eq!(data.series[0].values, [Some(2668.0), Some(3858.0)]);
}

#[test]
fn scatter_charts_pair_x_and_y_lines_named_after_x() {
    let sheet = sheet(&[
        &[V::T("Ratio"), V::T("Time")],
        &[V::N(0.5), V::N(27.0)],
        &[V::N(0.6), V::N(20.0)],
    ]);
    let data = chart_data(&chart(11, [0, 0, 2, 1], false), &sheet, Encoding::MacRoman, true).unwrap();
    assert_eq!(data.series.len(), 1);
    let series = &data.series[0];
    assert_eq!(series.name, "Ratio");
    assert_eq!(
        (series.x.clone(), series.values.clone()),
        (vec![Some(0.5), Some(0.6)], vec![Some(27.0), Some(20.0)])
    );
}

#[test]
fn a_huge_or_inverted_range_is_not_read() {
    let sheet = sheet(&[&[V::N(1.0)]]);
    assert!(chart_data(
        &chart(0, [0, 0, 9999, 200], false),
        &sheet,
        Encoding::MacRoman,
        false
    )
    .is_none());
    assert!(chart_data(&chart(0, [5, 0, 1, 1], false), &sheet, Encoding::MacRoman, false).is_none());
}
