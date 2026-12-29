//! Where a paragraph starts a page, column or section (re-exported from [`crate::style`]).

/// A paragraph piece cut at a column start AppleWorks saved with the body text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct StoredBreak {
    /// Saved columns (or pages) that start at this piece: layout moves on before it. More
    /// than one when AppleWorks left the columns before it empty.
    pub columns: u16,
    /// The paragraph goes on in the next piece: its last line is not the paragraph's last.
    pub continues: bool,
    /// The piece comes from a body whose saved column layout is known (even one column).
    pub saved_layout: bool,
}

impl StoredBreak {
    /// Whether a saved column starts at this piece.
    #[must_use]
    pub fn starts_column(&self) -> bool {
        self.columns > 0
    }
}

/// How a text section lays out the paragraphs from its first one on.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SectionStart {
    /// Left edge (from the content area's left) and width of each column, in points.
    pub columns: Vec<(f32, f32)>,
    /// The section starts on a new page (else below what the page holds).
    pub new_page: bool,
}
