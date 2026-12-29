//! Tab stops: where the text after a tab character starts.

use super::TextMeasure;
use crate::style::{Paragraph, ParagraphFormat, TabAlignment};

/// A tab stop found for a position: explicit, or a default (left) stop.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TabTarget {
    pub position: f32,
    pub alignment: TabAlignment,
    pub decimal: char,
    /// The stop's leader character.
    pub leader: Option<char>,
}

/// The first tab stop strictly right of `position` (both measured from the block's left
/// edge): an explicit stop if one is left, else the next multiple of the default interval
/// (a left stop).
#[must_use]
pub fn next_tab(format: &ParagraphFormat, position: f32) -> TabTarget {
    const EPSILON: f32 = 0.01;
    if let Some(stop) = format.tabs.iter().find(|t| t.position > position + EPSILON) {
        return TabTarget {
            position: stop.position,
            alignment: stop.alignment,
            decimal: stop.decimal,
            leader: stop.leader,
        };
    }
    let interval = format.default_tab_interval;
    let position = if interval <= 0.0 {
        position
    } else {
        ((position + EPSILON) / interval)
            .floor()
            .mul_add(interval, interval)
    };
    TabTarget {
        position,
        alignment: TabAlignment::Left,
        decimal: '.',
        leader: None,
    }
}

/// Where the text after a tab at `position` starts. `following` are the characters after
/// the tab (with their run index); the aligned text runs to the next tab or soft break.
/// Right, centre and decimal stops pull the text left, never left of `position`.
#[must_use]
pub fn tab_x(
    paragraph: &Paragraph,
    following: &[(char, usize)],
    position: f32,
    measure: &dyn TextMeasure,
) -> f32 {
    let target = next_tab(&paragraph.format, position);
    if target.alignment == TabAlignment::Left {
        return target.position;
    }
    let mut width = 0.0;
    let mut before_decimal = None;
    for &(c, run) in following.iter().take_while(|(c, _)| *c != '\t' && *c != '\n') {
        if c == target.decimal && before_decimal.is_none() {
            before_decimal = Some(width);
        }
        width += super::run_measure::run_advance(paragraph, run, c, measure);
    }
    let start = match target.alignment {
        TabAlignment::Center => target.position - width / 2.0,
        TabAlignment::Decimal => target.position - before_decimal.unwrap_or(width),
        TabAlignment::Right | TabAlignment::Left => target.position - width,
    };
    start.max(position)
}

#[cfg(test)]
mod tests {
    use super::next_tab;
    use crate::style::{ParagraphFormat, TabAlignment, TabStop};

    fn next_tab_stop(format: &ParagraphFormat, position: f32) -> f32 {
        next_tab(format, position).position
    }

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
                decimal: '.',
                leader: None,
            }],
            ..ParagraphFormat::default()
        };
        assert!((next_tab_stop(&format, 10.0) - 100.0).abs() < 0.001);
        assert!((next_tab_stop(&format, 100.0) - 108.0).abs() < 0.001);
    }
}
