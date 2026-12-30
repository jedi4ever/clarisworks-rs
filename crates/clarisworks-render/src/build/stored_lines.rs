//! A lone text box that AppleWorks saved with one line per paragraph keeps each paragraph
//! on one line. Its saved column (`TextFrame::stored_columns`) counts the lines it laid out;
//! when that is one per paragraph but a line of ours runs a few points past the box (our
//! widths are a rounding off, or a substitute font is wider), the box is widened to hold
//! it, growing away from the line's alignment edge, instead of wrapping a word that
//! AppleWorks printed on the line (public "Index" stationery titles: 200 points of title
//! in a 195.5-point box). A single word wider than the box is still broken: AppleWorks's
//! print breaks it inside the word although its saved column counts one line (public
//! "Social Studies" stationery: `COLORAD` / `O`).

use crate::alignment::Alignment;
use crate::layout::{break_paragraph, TextMeasure};
use crate::model::Rect;
use crate::style::Paragraph;
use clarisworks::StoredColumn;

/// The most a box widens, as a share of its width: past that our line is not AppleWorks's
/// line in another rounding but other text or another font, and wraps as before.
const MAX_GROWTH: f32 = 0.1;
/// Width a paragraph is measured in to get its one-line width.
const UNBOUNDED: f32 = 1.0e6;

/// `room`, widened so that each of `paragraphs` fits on one line when `columns` (the box's
/// saved columns) say AppleWorks laid them out one line each.
#[must_use]
pub fn room_for_stored_lines(
    columns: &[StoredColumn],
    paragraphs: &[Paragraph],
    room: Rect,
    measure: &dyn TextMeasure,
) -> Rect {
    let [column] = columns else {
        return room;
    };
    if paragraphs.is_empty() || usize::try_from(column.line_count).ok() != Some(paragraphs.len()) {
        return room;
    }
    let mut extra: f32 = 0.0;
    for paragraph in paragraphs {
        let lines = break_paragraph(paragraph, UNBOUNDED, measure);
        let [line] = lines.as_slice() else {
            return room; // a soft break: not one line however wide
        };
        let format = &paragraph.format;
        let needed = format.left_indent + format.first_line_indent + line.content_width + format.right_indent;
        if needed > room.width
            && !line
                .segments
                .iter()
                .any(|segment| segment.text.trim_end().contains(' '))
        {
            return room; // one word wider than the box: AppleWorks prints it broken too
        }
        extra = extra.max(needed - room.width);
    }
    if extra <= 0.0 || extra > room.width * MAX_GROWTH {
        return room;
    }
    let shift = match paragraphs[0].format.alignment {
        Alignment::Center => extra / 2.0,
        Alignment::Right => extra,
        Alignment::Left | Alignment::Justify => 0.0,
    };
    Rect {
        x: room.x - shift,
        width: room.width + extra,
        ..room
    }
}

#[cfg(test)]
#[path = "stored_lines_test.rs"]
mod tests;
