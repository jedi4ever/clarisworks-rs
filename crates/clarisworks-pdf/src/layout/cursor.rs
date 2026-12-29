//! The next free position while content flows down a page's columns, page after page.

use crate::model::Rect;

/// Rounding slack so a line that exactly fills the area still fits.
const EPSILON: f32 = 0.01;

/// Tracks where the next line goes: page, column and height inside the content area.
/// A page has one full-width column until a section sets several ([`Self::start_section`]).
#[derive(Debug, Clone)]
pub struct PageCursor {
    area: Rect,
    page: usize,
    y: f32,
    /// Left edge (from the area's left) and width of each column of the current section.
    columns: Vec<(f32, f32)>,
    column: usize,
    /// Where the current section's columns start on this page.
    section_top: f32,
    /// Lowest point anything reached on this page.
    low: f32,
    /// Objects text wraps around: (page, bounds).
    obstacles: Vec<(usize, Rect)>,
}

impl PageCursor {
    /// Starts at the top of `area` on page 0, in one full-width column.
    #[must_use]
    pub fn new(area: Rect) -> Self {
        PageCursor {
            area,
            page: 0,
            y: area.y,
            columns: vec![(0.0, area.width)],
            column: 0,
            section_top: area.y,
            low: area.y,
            obstacles: Vec::new(),
        }
    }

    /// Sets the objects lines wrap around: (page, bounds).
    pub fn set_obstacles(&mut self, obstacles: Vec<(usize, Rect)>) {
        self.obstacles = obstacles;
    }

    /// The wrap objects on the current page.
    #[must_use]
    pub fn obstacles(&self) -> Vec<Rect> {
        self.obstacles
            .iter()
            .filter(|(page, _)| *page == self.page)
            .map(|&(_, rect)| rect)
            .collect()
    }

    /// Top of the next line.
    #[must_use]
    pub fn y(&self) -> f32 {
        self.y
    }

    /// Moves down to `y` (below an object a line could not pass); never starts a page.
    pub fn skip_to(&mut self, y: f32) {
        self.skip(y - self.y);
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

    /// Columns of the current section.
    #[must_use]
    pub fn column_count(&self) -> usize {
        self.columns.len()
    }

    /// Left edge (absolute) and width of the current column.
    #[must_use]
    pub fn column(&self) -> (f32, f32) {
        let (left, width) = self.columns[self.column];
        (self.area.x + left, width)
    }

    /// Whether nothing has been placed in the current column yet.
    #[must_use]
    pub fn at_page_top(&self) -> bool {
        self.y <= self.section_top + EPSILON
    }

    /// Continues on a fresh page, in the first column.
    pub fn new_page(&mut self) {
        self.page += 1;
        self.column = 0;
        self.y = self.area.y;
        self.section_top = self.area.y;
        self.low = self.area.y;
    }

    /// Continues in the next column of the section, or on a fresh page after the last.
    pub fn next_column(&mut self) {
        if self.column + 1 < self.columns.len() {
            self.column += 1;
            self.y = self.section_top;
        } else {
            self.new_page();
        }
    }

    /// Starts a section with `columns` (left edge from the area's left, width), below
    /// everything on this page, or on a new page when `new_page` (and the page is used).
    /// Columns that do not fit the area are scaled to fit; none at all keep one column.
    pub fn start_section(&mut self, columns: &[(f32, f32)], new_page: bool) {
        if new_page && self.low > self.area.y + EPSILON {
            self.new_page();
        }
        self.columns = fit_columns(columns, self.area.width);
        self.column = 0;
        self.section_top = self.low;
        self.y = self.low;
    }

    /// Moves down without placing anything (paragraph spacing); never starts a page.
    pub fn skip(&mut self, height: f32) {
        self.y += height.max(0.0);
        self.low = self.low.max(self.y.min(self.area.bottom()));
    }

    /// Reserves `height` points and returns `(page, top)`. Moves to the next column or page
    /// first when the space does not fit, unless the column is still empty (oversized
    /// content is not split).
    pub fn reserve(&mut self, height: f32) -> (usize, f32) {
        self.make_room(height);
        let top = self.y;
        self.y += height;
        self.low = self.low.max(self.y);
        (self.page, top)
    }
}

impl PageCursor {
    /// Moves to the next column or page when `height` does not fit below (unless the column
    /// is still empty), without reserving it.
    pub fn make_room(&mut self, height: f32) {
        if self.y + height > self.area.bottom() + EPSILON && !self.at_page_top() {
            self.next_column();
        }
    }
}

/// The columns, scaled down to fit `width` when they are wider; one full-width column when
/// there are none or they are degenerate.
fn fit_columns(columns: &[(f32, f32)], width: f32) -> Vec<(f32, f32)> {
    let right = columns.iter().map(|&(left, w)| left + w).fold(0.0, f32::max);
    let valid = columns
        .iter()
        .all(|&(left, w)| left >= 0.0 && w > 0.0 && left.is_finite());
    if columns.is_empty() || !valid || !right.is_finite() || right <= 0.0 {
        return vec![(0.0, width)];
    }
    let scale = if right > width { width / right } else { 1.0 };
    columns
        .iter()
        .map(|&(left, w)| (left * scale, w * scale))
        .collect()
}

#[cfg(test)]
#[path = "cursor_test.rs"]
mod tests;
