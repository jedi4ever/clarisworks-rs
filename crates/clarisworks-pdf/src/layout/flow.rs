//! Pagination: paragraphs flow down a content area's columns and continue on the next page.

use super::cursor::PageCursor;
use super::line_break::LineBreaker;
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
        if !cursor.at_page_top() {
            cursor.skip(paragraph.format.space_before);
        }
        let mut breaker = LineBreaker::new(paragraph, measure);
        while !breaker.is_done() {
            placed.push(next_line(&mut breaker, cursor));
        }
        cursor.skip(paragraph.format.space_after);
    }
    placed
}

/// Places the paragraph's next line where the cursor is, beside or below the page's wrap
/// objects (`wrap`), moving on to the next column or page when it does not fit.
fn next_line(breaker: &mut LineBreaker, cursor: &mut PageCursor) -> (usize, TextLine) {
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
            Ok((line, next, x)) => {
                let (page, top) = cursor.reserve(line.height());
                breaker.commit(next);
                return (page, to_text_line(&line, x, top));
            }
            Err(below) => cursor.skip_to(below),
        }
    }
    let (left, width) = cursor.column();
    let (line, next) = breaker.peek(width);
    let (page, top) = cursor.reserve(line.height());
    breaker.commit(next);
    (page, to_text_line(&line, left, top))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::fake::HalfEm;
    use crate::model::Rect;
    use crate::style::{SectionStart, StyledText, TextStyle};

    fn line_paragraph(text: &str) -> Paragraph {
        let style = TextStyle {
            size: 10.0,
            ..TextStyle::default()
        };
        Paragraph {
            runs: vec![StyledText::plain(text, style)],
            ..Paragraph::default()
        }
    }

    fn area() -> Rect {
        Rect {
            x: 72.0,
            y: 72.0,
            width: 100.0,
            height: 25.0,
        }
    }

    #[test]
    fn lines_continue_on_the_next_page() {
        let paragraphs: Vec<_> = (0..5).map(|i| line_paragraph(&format!("p{i}"))).collect();
        let mut cursor = PageCursor::new(area());
        let placed = flow_paragraphs(&paragraphs, &HalfEm, &mut cursor);
        let pages: Vec<usize> = placed.iter().map(|(page, _)| *page).collect();
        assert_eq!(pages, [0, 0, 1, 1, 2]);
        assert_eq!(cursor.page_count(), 3);
        // Baseline = top + ascent (0.8 of 10 pt).
        assert!((placed[1].1.baseline - 90.0).abs() < 0.001);
        assert!((placed[1].1.segments[0].x - 72.0).abs() < 0.001);
    }

    #[test]
    fn page_break_before_starts_a_page() {
        let mut second = line_paragraph("b");
        second.page_break_before = true;
        let mut cursor = PageCursor::new(area());
        let placed = flow_paragraphs(&[line_paragraph("a"), second], &HalfEm, &mut cursor);
        assert_eq!(placed[1].0, 1);
        assert!((placed[1].1.baseline - 80.0).abs() < 0.001);
    }

    #[test]
    fn sections_set_columns_and_column_breaks_move_to_the_next() {
        let mut first = line_paragraph("a");
        first.section = Some(SectionStart {
            columns: vec![(0.0, 40.0), (60.0, 40.0)],
            new_page: false,
        });
        let mut broken = line_paragraph("b");
        broken.column_break_before = true;
        let paragraphs = [line_paragraph("top"), first, broken, line_paragraph("c")];
        let mut cursor = PageCursor::new(area());
        let placed = flow_paragraphs(&paragraphs, &HalfEm, &mut cursor);
        let at: Vec<(usize, f32, f32)> = placed
            .iter()
            .map(|(page, line)| (*page, line.segments[0].x, line.baseline))
            .collect();
        // "a" below "top" in column 1; "b" breaks to column 2 at the section top.
        assert_eq!(
            at,
            [
                (0, 72.0, 80.0),
                (0, 72.0, 90.0),
                (0, 132.0, 90.0),
                (1, 72.0, 80.0)
            ]
        );
    }

    #[test]
    fn lines_wrap_around_page_objects_and_skip_past_wide_ones() {
        let mut cursor = PageCursor::new(area());
        // A banner across the first page's top 5 points (plus gutter), on page 0 only.
        let banner = Rect {
            x: 0.0,
            y: 72.0,
            width: 400.0,
            height: 5.0,
        };
        cursor.set_obstacles(vec![(0, banner)]);
        let placed = flow_paragraphs(&[line_paragraph("a"), line_paragraph("b")], &HalfEm, &mut cursor);
        // Below the banner and its 3-point gutter: top 80, baseline 88.
        assert!((placed[0].1.baseline - 88.0).abs() < 0.001);
        assert_eq!(placed[1].0, 1, "the second line no longer fits page 0");
        assert!((placed[1].1.baseline - 80.0).abs() < 0.001);
    }

    #[test]
    fn a_column_break_in_one_column_is_ignored() {
        let mut broken = line_paragraph("b");
        broken.column_break_before = true;
        let mut cursor = PageCursor::new(area());
        let placed = flow_paragraphs(&[line_paragraph("a"), broken], &HalfEm, &mut cursor);
        assert_eq!(placed[1].0, 0);
    }
}
