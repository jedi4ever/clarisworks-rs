//! A ClarisWorks ruler (`Document.rulers`) as the renderer's [`ParagraphFormat`].
//!
//! Values are used as stored (`docs/format/styles.md`): indents from the text area's
//! edges (the right indent from the right edge), the first-line indent relative to the left
//! indent, tab positions from the left edge. Corrupt rulers exist (one in the corpus has a
//! 63.8-inch indent), so lengths are clamped to ten inches.

use crate::style::{Alignment, ParagraphFormat, TabAlignment, TabStop};
use clarisworks::{Alignment as RulerAlignment, LineSpacing, Ruler, TabAlignment as RulerTab, TextFrame};

/// Ten inches: no ruler length beyond this is used as stored.
const MAX_LENGTH: f32 = 720.0;
/// Character a decimal tab aligns on when the ruler stores none.
const DEFAULT_DECIMAL: char = '.';

/// The ruler of the paragraph run covering byte `start` of `frame` (the last run starting at
/// or before it), when the run resolves to a ruler.
#[must_use]
pub fn ruler_at<'d>(rulers: &'d [Ruler], frame: &TextFrame, start: usize) -> Option<&'d Ruler> {
    let run = frame
        .paragraphs
        .iter()
        .take_while(|run| run.start as usize <= start)
        .last()?;
    rulers.get(usize::from(run.ruler_id?))
}

/// The renderer's format for `ruler`.
#[must_use]
pub fn format_from_ruler(ruler: &Ruler) -> ParagraphFormat {
    let length = |v: f32| {
        if v.is_finite() {
            v.clamp(-MAX_LENGTH, MAX_LENGTH)
        } else {
            0.0
        }
    };
    let space = |v: f32| length(v).max(0.0);
    let (line_spacing, line_height) = match ruler.line_spacing {
        Some(LineSpacing::Proportional(factor)) if factor.is_finite() && factor > 0.0 => {
            (factor.min(10.0), None)
        }
        Some(LineSpacing::Points(points)) if points.is_finite() && points > 0.0 => {
            (1.0, Some(points.min(MAX_LENGTH)))
        }
        _ => (1.0, None),
    };
    let mut tabs: Vec<TabStop> = ruler
        .tabs
        .iter()
        .filter(|tab| tab.position.is_finite() && (0.0..=MAX_LENGTH * 2.0).contains(&tab.position))
        .map(|tab| TabStop {
            position: tab.position,
            alignment: match tab.alignment {
                RulerTab::Left => TabAlignment::Left,
                RulerTab::Center => TabAlignment::Center,
                RulerTab::Right => TabAlignment::Right,
                RulerTab::Decimal => TabAlignment::Decimal,
            },
            decimal: match tab.decimal_char {
                0x21..=0x7e => char::from(tab.decimal_char),
                _ => DEFAULT_DECIMAL,
            },
            leader: tab.leader.filter(u8::is_ascii_graphic).map(char::from),
        })
        .collect();
    tabs.sort_by(|a, b| a.position.total_cmp(&b.position));
    ParagraphFormat {
        alignment: match ruler.alignment {
            RulerAlignment::Left => Alignment::Left,
            RulerAlignment::Center => Alignment::Center,
            RulerAlignment::Right => Alignment::Right,
            RulerAlignment::Justify => Alignment::Justify,
        },
        left_indent: length(ruler.left_indent),
        right_indent: length(ruler.right_indent),
        first_line_indent: length(ruler.first_line_indent),
        space_before: space(ruler.space_before),
        space_after: space(ruler.space_after),
        line_spacing,
        line_height,
        tabs,
        ..ParagraphFormat::default()
    }
}
