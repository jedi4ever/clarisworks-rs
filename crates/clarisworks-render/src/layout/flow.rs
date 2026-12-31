//! Pagination: paragraphs flow down a content area's columns and continue on the next page.

use super::cursor::PageCursor;
use super::line_break::{BrokenLine, LineBreaker};
use super::page_notes::{note_marks, PageNotes};
use super::place::to_text_line;
use super::wrap::fit_line;
use super::TextMeasure;
use crate::model::TextLine;
use crate::style::Paragraph;

/// Lays paragraphs out in `cursor`'s area, column after column and page after page. A
/// paragraph that starts a section sets the columns; a column break moves to the next
/// column (ignored in a single column). Returns each line with the page it landed on; the
/// cursor ends below the last line.
pub fn flow_paragraphs(
    paragraphs: &[Paragraph],
    measure: &dyn TextMeasure,
    cursor: &mut PageCursor,
) -> Vec<(usize, TextLine)> {
    flow_paragraphs_with_notes(paragraphs, measure, cursor, None)
}

/// Like [`flow_paragraphs`], with footnotes at the page bottom: a line holding a mark
/// brings its note onto its page (the line moves on when both do not fit) and the body of
/// each page stops above its notes.
pub fn flow_paragraphs_with_notes(
    paragraphs: &[Paragraph],
    measure: &dyn TextMeasure,
    cursor: &mut PageCursor,
    mut notes: Option<&mut PageNotes>,
) -> Vec<(usize, TextLine)> {
    let mut placed = Vec::new();
    for paragraph in paragraphs {
        if paragraph.page_break_before {
            cursor.new_page();
        }
        if let Some(section) = &paragraph.section {
            cursor.start_section(&section.columns, section.new_page);
        } else if paragraph.column_break_before && cursor.column_count() > 1 {
            cursor.next_column();
        }
        if paragraph.stored.starts_column() && !cursor.at_page_top() {
            cursor.next_column();
        }
        if !cursor.at_page_top() {
            cursor.skip(paragraph.format.space_before);
        }
        let mut breaker = LineBreaker::new(paragraph, measure);
        while !breaker.is_done() {
            placed.push(next_line(&mut breaker, cursor, notes.as_deref_mut()));
        }
        cursor.skip(paragraph.format.space_after);
    }
    placed
}

/// Places the paragraph's next line where the cursor is, beside or below the page's wrap
/// objects (`wrap`), moving on to the next column or page when it does not fit.
fn next_line(
    breaker: &mut LineBreaker,
    cursor: &mut PageCursor,
    notes: Option<&mut PageNotes>,
) -> (usize, TextLine) {
    // A few rounds: below an object, the line may land in another column or page.
    for _ in 0..8 {
        let (left, width) = cursor.column();
        let (line, _) = breaker.peek(width);
        cursor.make_room(line.height());
        let (left_now, width_now) = cursor.column();
        let obstacles = cursor.obstacles();
        if (left_now, width_now) != (left, width) && obstacles.is_empty() {
            continue;
        }
        match fit_line(breaker, &obstacles, cursor.y(), left_now, width_now) {
            Ok((line, next)) => {
                let marks = note_marks(&line);
                if !fits_with_notes(&line, &marks, cursor, notes.as_deref()) {
                    cursor.next_column();
                    continue;
                }
                let (page, top) = cursor.reserve(line.height());
                breaker.commit(next);
                place_notes(&marks, page, top + line.height(), cursor, notes);
                return (page, to_text_line(&line, left_now, top));
            }
            Err(below) => cursor.skip_to(below),
        }
    }
    let (left, width) = cursor.column();
    let (line, next) = breaker.peek(width);
    let (page, top) = cursor.reserve(line.height());
    breaker.commit(next);
    place_notes(&note_marks(&line), page, top + line.height(), cursor, notes);
    (page, to_text_line(&line, left, top))
}

/// Whether `line` and the notes of its marks fit on the current page (always at the top
/// of a column: a note too long for any page continues on the next).
fn fits_with_notes(
    line: &BrokenLine,
    marks: &[usize],
    cursor: &PageCursor,
    notes: Option<&PageNotes>,
) -> bool {
    let Some(notes) = notes.filter(|_| !marks.is_empty()) else {
        return true;
    };
    let extra = notes.extra(cursor.page(), marks);
    cursor.at_page_top() || cursor.y() + line.height() + extra <= cursor.bottom() + 0.01
}

/// Adds the notes of `marks` to `page` below a line ending at `line_bottom`, and keeps their
/// height free on every page they reach.
fn place_notes(
    marks: &[usize],
    page: usize,
    line_bottom: f32,
    cursor: &mut PageCursor,
    notes: Option<&mut PageNotes>,
) {
    let Some(notes) = notes.filter(|_| !marks.is_empty()) else {
        return;
    };
    notes.add(page, marks, cursor.area().bottom() - line_bottom);
    for held in notes.pages() {
        cursor.set_reserve(held, notes.height(held));
    }
}

#[cfg(test)]
#[path = "flow_test.rs"]
mod tests;
