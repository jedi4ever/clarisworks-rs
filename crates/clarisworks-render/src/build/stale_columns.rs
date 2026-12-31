//! Whether the body's saved column starts (`TextFrame::stored_columns`, ADR 0029) still hold
//! (ADR 0061): AppleWorks lays the text out again when it prints, so a column saved by an
//! older layout (another version, fonts or printer) starts where that layout put it, not
//! where the print does. Public "Telesales Script - Inbound" (ClarisWorks 5): its first column
//! was saved with 50 lines, AppleWorks 6 breaks the same text into 49 and prints one more
//! paragraph on page 1. The saved starts are dropped when a full saved column's line count or
//! used height is not what our lines give its text at its width, for a body of one column per
//! page (inline graphics included since ADR 0074: with their measured heights, ADR 0061,
//! re-flowing made 5 public files closer and none clearly worse), in a file saved before
//! AppleWorks 6: AppleWorks 6 saved its own print layout, so there a count that differs is our
//! line break that is off (re-flowing made 6 of 800 private AppleWorks 6 documents worse and
//! none better).

use super::text_runs::frame_paragraphs_for_layout;
use crate::layout::{break_paragraph, BrokenLine, TextMeasure};
use crate::style::Paragraph;
use clarisworks::{Document, Encoding, Generation, StoredColumn};
use std::cell::Cell;

thread_local! {
    /// Set while a layout ignores the body's saved column starts.
    static IGNORED: Cell<bool> = const { Cell::new(false) };
}

/// Whether the layout under way ignores the saved column starts.
#[must_use]
pub fn saved_columns_ignored() -> bool {
    IGNORED.with(Cell::get)
}

/// Runs `layout` with the body's saved column starts ignored when they no longer hold.
pub fn with_current_columns<T>(
    doc: &Document,
    encoding: Encoding,
    measure: &dyn TextMeasure,
    layout: impl FnOnce() -> T,
) -> T {
    let ignore = !saved_columns_hold(doc, encoding, measure);
    let before = IGNORED.with(|cell| cell.replace(ignore));
    let result = layout();
    IGNORED.with(|cell| cell.set(before));
    result
}

/// Whether the body's saved columns hold for our layout (true when there is nothing to check).
#[must_use]
pub fn saved_columns_hold(doc: &Document, encoding: Encoding, measure: &dyn TextMeasure) -> bool {
    if !columns_may_be_stale(doc.generation()) {
        return true;
    }
    let Some(main) = doc.main_text_frame() else {
        return true;
    };
    let columns = &main.stored_columns;
    let one_width = columns.windows(2).all(|pair| pair[0].width == pair[1].width);
    if columns.len() < 2 || main.sections.len() > 1 || !one_width {
        return true;
    }
    columns_hold(
        &frame_paragraphs_for_layout(doc, main, encoding),
        columns,
        measure,
    )
}

/// Whether a file saved by `generation` can hold columns of an older layout: AppleWorks 6
/// saved the layout it prints, older versions one that AppleWorks 6 may break differently.
#[must_use]
pub fn columns_may_be_stale(generation: Generation) -> bool {
    generation != Generation::AppleWorks6
}

/// Whether every saved column but the last (which also counts the empty line after the final
/// return) holds as many lines as `paragraphs` (cut at the saved starts) break into at its
/// width.
#[must_use]
pub fn columns_hold(paragraphs: &[Paragraph], columns: &[StoredColumn], measure: &dyn TextMeasure) -> bool {
    let mut counts = vec![(0usize, 0.0f32); columns.len()];
    let mut column = 0usize;
    for paragraph in paragraphs {
        column += usize::from(paragraph.stored.columns);
        let Some(saved) = columns.get(column) else {
            return true; // more starts than columns: not a layout we can check
        };
        let lines = break_paragraph(paragraph, f32::from(saved.width.max(1)), measure);
        let format = &paragraph.format;
        counts[column].0 += lines.len();
        counts[column].1 +=
            format.space_before + format.space_after + lines.iter().map(BrokenLine::height).sum::<f32>();
    }
    let full = columns.len().saturating_sub(1);
    columns[..full]
        .iter()
        .zip(&counts)
        .all(|(saved, &(lines, height))| {
            usize::try_from(saved.line_count).ok() == Some(lines)
                && (f32::from(saved.used_height) - height).abs() < HEIGHT_SLACK
        })
}

/// How far a saved column's used height may be from our lines' before it counts as another
/// layout: public `About the AppleScripts` (ClarisWorks 5) saved 42 lines in 620 points,
/// AppleWorks 6 (and we) set them in about 520 and print four more lines on page 1 (ADR 0074).
const HEIGHT_SLACK: f32 = 6.0;

#[cfg(test)]
#[path = "stale_columns_test.rs"]
mod tests;
