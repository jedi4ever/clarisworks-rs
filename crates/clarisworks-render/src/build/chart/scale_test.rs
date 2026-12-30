use super::*;
use crate::build::chart::test_support::chart;

fn axis(max: f64, min: f64, step: f64, flags: u16) -> ChartAxis {
    let mut axis = chart(0, [0, 0, 1, 1], false).y_axis;
    (axis.max, axis.min, axis.step, axis.flags) = (max, min, step, flags);
    axis
}

fn steps(axis: &ChartAxis) -> (f64, f64, f64) {
    let scale = axis_scale(axis, 0.0, 1.0);
    (scale.min, scale.max, scale.step)
}

#[test]
fn a_saved_scale_without_a_step_is_labelled_by_powers_of_ten() {
    // The corpus charts AppleWorks printed: Memo 1, Annual Report, Newsletter 2, Mortgage
    // Analyzer, Lease vs Purchase, Investment Tracker, Event Budget.
    assert_eq!(steps(&axis(8000.0, 0.0, 0.0, 0x68)), (0.0, 8000.0, 1000.0));
    assert_eq!(steps(&axis(7000.0, 0.0, 0.0, 0x68)).2, 1000.0);
    assert_eq!(steps(&axis(500.0, 0.0, 0.0, 0x68)).2, 100.0);
    assert_eq!(steps(&axis(2000.0, 0.0, 0.0, 0x68)).2, 1000.0);
    assert_eq!(steps(&axis(50000.0, 0.0, 0.0, 0x68)).2, 10000.0);
    assert!((steps(&axis(0.2, -0.1, 0.0, 0x68)).2 - 0.1).abs() < 1e-9);
    assert_eq!(steps(&axis(120_000.0, 0.0, 0.0, 0x6a)).2, 10000.0);
}

#[test]
fn a_saved_step_wins_and_a_typed_scale_without_one_goes_in_fifths() {
    assert_eq!(steps(&axis(200.0, 0.0, 25.0, 0x62)).2, 25.0);
    assert_eq!(steps(&axis(20.0, 0.0, 0.0, 0x62)).2, 4.0);
}

#[test]
fn an_unsaved_scale_rounds_the_values_up() {
    let scale = axis_scale(&axis(0.0, 0.0, 0.0, 0x68), -0.04, 0.42);
    assert!((scale.max - 0.5).abs() < 1e-9 && (scale.min + 0.04).abs() < 1e-9);
    let ticks = Scale {
        min: -0.1,
        max: 0.2,
        step: 0.1,
    }
    .ticks();
    assert_eq!(ticks.len(), 4);
    assert_eq!(ticks[1], 0.0);
}

#[test]
fn labels_use_the_cells_number_format() {
    let currency = CellFormat {
        number: clarisworks::NumberFormat::Currency,
        digits: 2,
        thousands: true,
        ..CellFormat::default()
    };
    assert_eq!(
        value_label(120_000.0, Some(currency), Encoding::MacRoman),
        "$120,000.00"
    );
    assert_eq!(value_label(0.2, None, Encoding::MacRoman), "0.2");
}
