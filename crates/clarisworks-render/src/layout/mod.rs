//! Text layout: line breaking, tab stops, alignment and pagination.
//!
//! Layout only needs advance widths and vertical metrics, through [`TextMeasure`], so it is
//! tested with a fixed-width fake and run with the bundled fonts.

mod columns;
mod cursor;
mod flow;
mod justify;
mod line_break;
mod line_build;
mod line_spacing;
mod page_notes;
mod place;
mod run_measure;
mod tabs;
mod wrap;

pub use cursor::PageCursor;
pub use flow::{flow_paragraphs, flow_paragraphs_with_notes};
pub use line_break::{break_paragraph, BrokenLine, LineBreaker};
pub use page_notes::{note_marks, PageNotes};
pub use place::{lay_out_block, lay_out_block_around, to_text_line};
pub use wrap::{fit_line, free_stretches, OUTLINE_SLICE};

use crate::style::TextStyle;

/// Vertical metrics of a style, in points (all positive).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LineMetrics {
    /// Height above the baseline.
    pub ascent: f32,
    /// Depth below the baseline.
    pub descent: f32,
    /// Extra space between lines.
    pub leading: f32,
}

/// What layout needs to know about fonts.
pub trait TextMeasure {
    /// Advance width of `ch` in points (the replacement glyph's when the font lacks it).
    fn advance(&self, style: &TextStyle, ch: char) -> f32;
    /// Ascent, descent and line gap of the style's font at its size.
    fn metrics(&self, style: &TextStyle) -> LineMetrics;
}

#[cfg(test)]
pub(crate) mod fake {
    use super::{LineMetrics, TextMeasure};
    use crate::style::TextStyle;

    /// Every character is `size / 2` wide; ascent 0.8, descent 0.2 of the size.
    pub struct HalfEm;

    impl TextMeasure for HalfEm {
        fn advance(&self, style: &TextStyle, _ch: char) -> f32 {
            style.size / 2.0
        }
        fn metrics(&self, style: &TextStyle) -> LineMetrics {
            LineMetrics {
                ascent: style.size * 0.8,
                descent: style.size * 0.2,
                leading: 0.0,
            }
        }
    }
}
