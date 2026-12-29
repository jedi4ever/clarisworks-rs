//! Tab stops: where the text after a tab character starts.

use crate::style::ParagraphFormat;

/// The first tab stop strictly right of `position` (both measured from the block's left
/// edge): an explicit stop if one is left, else the next multiple of the default interval.
#[must_use]
pub fn next_tab_stop(format: &ParagraphFormat, position: f32) -> f32 {
    const EPSILON: f32 = 0.01;
    if let Some(stop) = format.tabs.iter().find(|t| t.position > position + EPSILON) {
        return stop.position;
    }
    let interval = format.default_tab_interval;
    if interval <= 0.0 {
        return position;
    }
    ((position + EPSILON) / interval)
        .floor()
        .mul_add(interval, interval)
}

#[cfg(test)]
mod tests {
    use super::next_tab_stop;
    use crate::style::{ParagraphFormat, TabAlignment, TabStop};

    #[test]
    fn default_stops_every_half_inch() {
        let format = ParagraphFormat::default();
        assert!((next_tab_stop(&format, 0.0) - 36.0).abs() < 0.001);
        assert!((next_tab_stop(&format, 36.0) - 72.0).abs() < 0.001);
        assert!((next_tab_stop(&format, 50.0) - 72.0).abs() < 0.001);
    }

    #[test]
    fn explicit_stops_come_first() {
        let format = ParagraphFormat {
            tabs: vec![TabStop {
                position: 100.0,
                alignment: TabAlignment::Left,
            }],
            ..ParagraphFormat::default()
        };
        assert!((next_tab_stop(&format, 10.0) - 100.0).abs() < 0.001);
        assert!((next_tab_stop(&format, 100.0) - 108.0).abs() < 0.001);
    }
}
