//! The labels in a printed spreadsheet's heading cells, placed as AppleWorks prints them
//! (ADR 0070, public spreadsheet prints: 5,577 row and 1,030 column labels). AppleWorks lays
//! a label out in its heading font with whole-point widths (digits 7 points; `A`, `M`, `W`
//! 8; `I` 4; other letters 6), centres that width in the cell rounding down, and puts the
//! baseline 4 points above the cell's bottom edge. `LaserWriter 8` prints it in Helvetica Bold
//! 9.36 (its stand-in for the 9-point Geneva bold) and spreads a number of `n` digits until
//! its last glyph ends at the laid-out width (`3.589(10)A`, `2.692(100)A`). We draw the
//! digits unspread, centred on that span: spread digits read back as `1 0` from the PDF.

use crate::model::{Rect, RenderItem, TextBlock, TextLine, TextSegment};
use crate::style::{FontFamily, TextStyle};

/// The size `LaserWriter 8` prints heading labels at.
const LABEL_SIZE: f32 = 9.36;
/// Helvetica-Bold's digit advance at [`LABEL_SIZE`] (0.556 em).
const DIGIT: f32 = 0.556 * LABEL_SIZE;
/// Points from the label's baseline down to its cell's bottom edge.
const ABOVE_BOTTOM: f32 = 4.0;

/// The width AppleWorks lays `text` out at.
#[must_use]
pub fn label_width(text: &str) -> f32 {
    text.chars()
        .map(|c| match c {
            '0'..='9' => 7.0,
            'A' | 'M' | 'W' => 8.0,
            'I' => 4.0,
            _ => 6.0,
        })
        .sum()
}

/// `text` centred in the cell `left`..`left + width` whose bottom edge is `bottom`.
#[must_use]
pub fn heading_label(text: String, left: f32, width: f32, bottom: f32) -> RenderItem {
    let laid_out = label_width(&text);
    let x = (left + (width - laid_out) / 2.0).floor() + spread_shift(&text, laid_out);
    let baseline = bottom - ABOVE_BOTTOM;
    let style = TextStyle {
        family: FontFamily::Sans,
        bold: true,
        size: LABEL_SIZE,
        ..TextStyle::default()
    };
    RenderItem::TextBlock(TextBlock {
        rect: Rect {
            x,
            y: baseline - LABEL_SIZE,
            width: laid_out,
            height: LABEL_SIZE + ABOVE_BOTTOM,
        },
        lines: vec![TextLine {
            baseline,
            segments: vec![TextSegment {
                x,
                width: 0.0,
                text,
                style,
                inline: None,
                field: None,
            }],
        }],
        ..TextBlock::default()
    })
}

/// How far unspread digits move right to sit in the middle of the span AppleWorks spreads
/// them over; 0 for one character and for letters (printed unspread).
fn spread_shift(text: &str, laid_out: f32) -> f32 {
    let count = text.chars().count();
    if count < 2 || !text.chars().all(|c| c.is_ascii_digit()) {
        return 0.0;
    }
    // Labels are row numbers: a handful of digits.
    #[allow(clippy::cast_precision_loss)]
    let natural = count as f32 * DIGIT;
    (laid_out - natural) / 2.0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn placed(item: &RenderItem) -> (f32, f32) {
        let RenderItem::TextBlock(block) = item else {
            panic!("a text block")
        };
        (block.lines[0].segments[0].x, block.lines[0].baseline)
    }

    #[test]
    fn labels_centre_their_laid_out_width_rounding_down() {
        // Cashflow Statement: the row band's cells run from x 8 for 29 points, row 1's bottom
        // edge is at 38; column A runs from 37 for 220 points above a bottom edge at 20.
        assert_eq!(placed(&heading_label("1".into(), 8.0, 29.0, 38.0)), (19.0, 34.0));
        assert_eq!(placed(&heading_label("A".into(), 37.0, 220.0, 20.0)).0, 143.0);
        assert_eq!(placed(&heading_label("B".into(), 257.0, 66.0, 20.0)).0, 287.0);
        assert_eq!(label_width("WIZ"), 18.0);
    }

    #[test]
    fn numbers_sit_in_the_middle_of_the_span_appleworks_spreads_them_over() {
        // `15 :M 3.589(10)A`: AppleWorks's digits span 15 to 29; ours start 1.8 points in.
        let (x, _) = placed(&heading_label("10".into(), 8.0, 29.0, 38.0));
        assert!((x - (15.0 + (14.0 - 2.0 * DIGIT) / 2.0)).abs() < 0.001, "{x}");
        let (x, _) = placed(&heading_label("100".into(), 8.0, 29.0, 38.0));
        assert!((x - (12.0 + (21.0 - 3.0 * DIGIT) / 2.0)).abs() < 0.001, "{x}");
    }
}
