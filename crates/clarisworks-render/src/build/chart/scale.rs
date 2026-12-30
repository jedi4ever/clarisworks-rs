//! A value axis's scale and labels. AppleWorks saves the scale it last drew (the axis's
//! maximum and minimum, and the step when one was typed in); without a saved step it labels
//! every power of ten below the range, or every tenth of it when the range is under 1.5
//! powers (`Event Budget`: $0 to $120,000 by $10,000), and a typed-in scale without a step in
//! fifths (`Function Lesson`: 0 to 20 by 4). Labels use the number format of the first charted
//! value (`docs/format/charts.md`, "Axes").

use clarisworks::{Cell, CellFormat, CellValue, ChartAxis, Encoding};

/// Most labelled values on an axis.
const MAX_TICKS: usize = 100;
/// The axis flag of an automatic step (clear on the three axes with a typed-in scale).
const AUTO_STEP: u16 = 0x08;

/// The values an axis spans and the distance between its labels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Scale {
    /// The value at the axis's start.
    pub min: f64,
    /// The value at its end.
    pub max: f64,
    /// The distance between labelled values.
    pub step: f64,
}

impl Scale {
    /// The labelled values from `min` to `max`.
    #[must_use]
    pub fn ticks(&self) -> Vec<f64> {
        let count = ((self.max - self.min) / self.step + 1e-6).floor();
        let count = if count.is_finite() {
            count.clamp(0.0, MAX_TICKS as f64)
        } else {
            0.0
        };
        // `count` is a small whole number here.
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        (0..=count as usize)
            .map(|i| {
                let value = self.min + self.step * i as f64;
                if value.abs() < self.step * 1e-9 {
                    0.0
                } else {
                    value
                }
            })
            .collect()
    }

    /// Where `value` lies between `from` (at `min`) and `to` (at `max`), kept on the axis.
    #[must_use]
    pub fn position(&self, value: f64, from: f32, to: f32) -> f32 {
        let share = ((value - self.min) / (self.max - self.min)).clamp(0.0, 1.0);
        // Page coordinates are f32.
        #[allow(clippy::cast_possible_truncation)]
        let share = share as f32;
        from + (to - from) * share
    }
}

/// The scale of `axis` for values from `low` to `high`: the saved one when it is set,
/// else round numbers around the values and zero.
#[must_use]
pub fn axis_scale(axis: &ChartAxis, low: f64, high: f64) -> Scale {
    let (min, max) = if axis.max > axis.min && axis.max.is_finite() && axis.min.is_finite() {
        (axis.min, axis.max)
    } else {
        let max = round_up(high.max(0.0));
        let min = -round_up(-low.min(0.0));
        (min, if max > min { max } else { min + 1.0 })
    };
    let range = max - min;
    let saved = axis.step > 0.0 && range / axis.step <= MAX_TICKS as f64;
    let step = if saved {
        axis.step
    } else if axis.flags & AUTO_STEP == 0 {
        range / 5.0
    } else {
        let power = 10f64.powf(range.log10().floor());
        if range / power < 1.5 {
            power / 10.0
        } else {
            power
        }
    };
    Scale { min, max, step }
}

/// `value` rounded up to a whole multiple of its power of ten (0 stays 0).
fn round_up(value: f64) -> f64 {
    if value <= 0.0 || !value.is_finite() {
        return 0.0;
    }
    let power = 10f64.powf(value.log10().floor());
    (value / power).ceil() * power
}

/// A label for `value` in the cells' number `format` (general without one).
#[must_use]
pub fn value_label(value: f64, format: Option<CellFormat>, encoding: Encoding) -> String {
    let cell = Cell {
        row: 0,
        column: 0,
        value: CellValue::Number {
            value,
            raw: Vec::new(),
        },
        offset: 0,
        style: None,
        format: format.unwrap_or_default(),
        font: None,
    };
    cell.shown_text(encoding)
}

#[cfg(test)]
#[path = "scale_test.rs"]
mod tests;
