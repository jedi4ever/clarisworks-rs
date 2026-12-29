//! Pagination: paragraphs flow down a content area and continue on the next page.

use super::line_break::break_paragraph;
use super::place::to_text_line;
use super::TextMeasure;
use crate::model::{Rect, TextLine};
use crate::style::Paragraph;

/// Tracks the next free position in a page's content area while content is flowed.
#[derive(Debug, Clone)]
pub struct PageCursor {
    area: Rect,
    page: usize,
    y: f32,
}

/// Rounding slack so a line that exactly fills the area still fits.
const EPSILON: f32 = 0.01;

impl PageCursor {
    /// Starts at the top of `area` on page 0.
    #[must_use]
    pub fn new(area: Rect) -> Self {
        PageCursor {
            area,
            page: 0,
            y: area.y,
        }
    }

    /// The content area every page uses.
    #[must_use]
    pub fn area(&self) -> Rect {
        self.area
    }

    /// Index of the current page.
    #[must_use]
    pub fn page(&self) -> usize {
        self.page
    }

    /// Pages touched so far (at least one).
    #[must_use]
    pub fn page_count(&self) -> usize {
        self.page + 1
    }

    /// Whether nothing has been placed on the current page yet.
    #[must_use]
    pub fn at_page_top(&self) -> bool {
        self.y <= self.area.y + EPSILON
    }

    /// Continues on a fresh page.
    pub fn new_page(&mut self) {
        self.page += 1;
        self.y = self.area.y;
    }

    /// Moves down without placing anything (paragraph spacing); never starts a page.
    pub fn skip(&mut self, height: f32) {
        self.y += height.max(0.0);
    }

    /// Reserves `height` points and returns `(page, top)`. Starts a new page first when the
    /// space does not fit, unless the page is still empty (oversized content is not split).
    pub fn reserve(&mut self, height: f32) -> (usize, f32) {
        if self.y + height > self.area.bottom() + EPSILON && !self.at_page_top() {
            self.new_page();
        }
        let top = self.y;
        self.y += height;
        (self.page, top)
    }
}

/// Lays paragraphs out in `cursor`'s area, page after page. Returns each line with the page
/// it landed on; the cursor ends below the last line.
pub fn flow_paragraphs(
    paragraphs: &[Paragraph],
    measure: &dyn TextMeasure,
    cursor: &mut PageCursor,
) -> Vec<(usize, TextLine)> {
    let area = cursor.area();
    let mut placed = Vec::new();
    for paragraph in paragraphs {
        if paragraph.page_break_before {
            cursor.new_page();
        }
        if !cursor.at_page_top() {
            cursor.skip(paragraph.format.space_before);
        }
        for line in break_paragraph(paragraph, area.width, measure) {
            let (page, top) = cursor.reserve(line.height());
            placed.push((page, to_text_line(&line, area.x, top)));
        }
        cursor.skip(paragraph.format.space_after);
    }
    placed
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::fake::HalfEm;
    use crate::style::{StyledText, TextStyle};

    fn line_paragraph(text: &str) -> Paragraph {
        let style = TextStyle {
            size: 10.0,
            ..TextStyle::default()
        };
        Paragraph {
            runs: vec![StyledText {
                text: text.into(),
                style,
            }],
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
    fn oversized_content_is_placed_on_an_empty_page_without_looping() {
        let mut cursor = PageCursor::new(area());
        assert_eq!(cursor.reserve(500.0), (0, 72.0));
        assert_eq!(cursor.reserve(5.0), (1, 72.0));
    }
}
