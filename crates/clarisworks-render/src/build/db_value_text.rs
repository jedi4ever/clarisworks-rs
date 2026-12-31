//! A database field value's text in its box, cut at the box's bottom as AppleWorks prints
//! it (ADR 0063).

use crate::layout::{lay_out_block, TextMeasure};
use crate::model::{Rect, RenderItem, TableItem, TextBlock};
use crate::style::Paragraph;

/// Points AppleWorks's clip reaches past a field box's left, top and right edges; its
/// bottom is the box's bottom (the PostScript of every public database print).
const CLIP_OUTSET: f32 = 36.0;
/// Room below a box for every line of a long value (more than a page).
const TALL: f32 = 2000.0;

/// A value's text from the box's top: lines that fit, or, when the value is longer, every
/// line cut at the box's bottom as AppleWorks prints it (the second line's top shows; its
/// words are in the print, public `Medical CW2DBase`).
pub fn clipped_text(rect: Rect, paragraphs: &[Paragraph], measure: &dyn TextMeasure) -> RenderItem {
    let fitted = lay_out_block(rect, paragraphs, measure);
    let tall = Rect {
        height: rect.height + TALL,
        ..rect
    };
    let all = lay_out_block(tall, paragraphs, measure);
    if all.lines.len() == fitted.lines.len() {
        return RenderItem::TextBlock(fitted);
    }
    let clip = Rect {
        x: rect.x - CLIP_OUTSET,
        y: rect.y - CLIP_OUTSET,
        width: rect.width + 2.0 * CLIP_OUTSET,
        height: rect.height + CLIP_OUTSET,
    };
    RenderItem::Table(TableItem {
        rect: clip,
        column_widths: Vec::new(),
        row_heights: Vec::new(),
        cells: vec![TextBlock { rect, ..all }],
        clips: vec![clip],
        grid: false,
    })
}

#[cfg(test)]
mod tests {
    use super::clipped_text;
    use crate::layout::fake::HalfEm;
    use crate::model::{Rect, RenderItem};
    use crate::style::{Paragraph, StyledText, TextStyle};

    fn paragraph(text: &str) -> Paragraph {
        let style = TextStyle {
            size: 10.0,
            ..TextStyle::default()
        };
        Paragraph {
            runs: vec![StyledText::plain(text, style)],
            ..Paragraph::default()
        }
    }

    fn rect(height: f32) -> Rect {
        Rect {
            x: 100.0,
            y: 100.0,
            width: 50.0,
            height,
        }
    }

    #[test]
    fn a_value_that_fits_is_a_plain_text_block() {
        let item = clipped_text(rect(30.0), &[paragraph("one two")], &HalfEm);
        assert!(matches!(item, RenderItem::TextBlock(block) if block.lines.len() == 1));
    }

    #[test]
    fn a_longer_value_keeps_every_line_cut_at_the_box_bottom() {
        // Four lines of 10 pt in a box 15 pt tall: one fits, the rest print under the clip.
        let text = "aaaaaaa bbbbbbb ccccccc ddddddd";
        let RenderItem::Table(table) = clipped_text(rect(15.0), &[paragraph(text)], &HalfEm) else {
            panic!("a clipped block");
        };
        assert_eq!(table.cells[0].lines.len(), 4);
        let clip = table.clips[0];
        assert!((clip.y + clip.height - 115.0).abs() < 1e-3);
        assert!(clip.x < 100.0 && clip.y < 100.0 && clip.x + clip.width > 150.0);
    }
}
