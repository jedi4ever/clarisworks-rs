//! Runs whose text or placement the page layout settles: page-number fields in text that
//! flows (the page is known only once a line lands on it) and footnote marks (their note
//! goes to the bottom of the mark's page).
//!
//! A page field is laid out with a placeholder of digits as wide as the largest number it
//! may show, then [`fill_page_fields`] writes the real number into the placed segment.

use crate::layout::TextMeasure;
use crate::model::{RenderItem, RenderPage, TextBlock, TextSegment};

/// What a run stands for beyond its characters.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunField {
    /// The number of the page the run lands on (1-based).
    PageNumber,
    /// The number of pages.
    PageCount,
    /// The page inside the section that AppleWorks starts on 0-based page `first_page`.
    SectionPage {
        /// The section's first page, 0-based.
        first_page: i16,
    },
    /// A footnote mark: note `number` goes to the bottom of this run's page.
    NoteAnchor {
        /// The footnote's number.
        number: usize,
    },
}

impl RunField {
    /// Whether the run's text is a placeholder for a number the page sets.
    #[must_use]
    pub fn is_page_field(self) -> bool {
        !matches!(self, RunField::NoteAnchor { .. })
    }

    /// The text the field shows on 0-based page `index` of `count` pages, the first page
    /// numbered `first` (the document's "Start at page", usually 1).
    #[must_use]
    pub fn page_text(self, index: usize, count: usize, first: usize) -> Option<String> {
        let page = index + 1;
        match self {
            RunField::PageNumber => Some((index + first).to_string()),
            RunField::PageCount => Some(count.to_string()),
            RunField::SectionPage { first_page } => {
                let start = usize::try_from(first_page).unwrap_or(0);
                Some(
                    page.checked_sub(start)
                        .filter(|&p| p > 0)
                        .unwrap_or(page)
                        .to_string(),
                )
            }
            RunField::NoteAnchor { .. } => None,
        }
    }
}

/// Digits a page field reserves before layout: those of `pages` (the page count stored in
/// the file), at least one.
#[must_use]
pub fn placeholder(pages: usize) -> String {
    "0".repeat(pages.max(1).to_string().len())
}

/// Writes each page field's number into its segment (text and width); the segment keeps
/// its place, so a number shorter than the placeholder leaves the rest of the line as is.
/// `first`: the number the first page prints.
pub fn fill_page_fields(pages: &mut [RenderPage], first: usize, measure: &dyn TextMeasure) {
    let count = pages.len();
    for (index, page) in pages.iter_mut().enumerate() {
        let at = (index, count, first);
        for item in &mut page.items {
            match item {
                RenderItem::TextBlock(block) => fill_block(block, at, measure),
                RenderItem::Table(table) => {
                    for cell in &mut table.cells {
                        fill_block(cell, at, measure);
                    }
                }
                _ => {}
            }
        }
    }
}

/// (page index, page count, first page number).
type PageAt = (usize, usize, usize);

fn fill_block(block: &mut TextBlock, at: PageAt, measure: &dyn TextMeasure) {
    for segment in block.lines.iter_mut().flat_map(|line| &mut line.segments) {
        fill_segment(segment, at, measure);
    }
}

fn fill_segment(segment: &mut TextSegment, (index, count, first): PageAt, measure: &dyn TextMeasure) {
    let Some(text) = segment
        .field
        .and_then(|field| field.page_text(index, count, first))
    else {
        return;
    };
    segment.width = text.chars().map(|c| measure.advance(&segment.style, c)).sum();
    segment.text = text;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fields_show_their_page() {
        assert_eq!(RunField::PageNumber.page_text(2, 9, 1).as_deref(), Some("3"));
        assert_eq!(
            RunField::PageNumber.page_text(0, 9, 0).as_deref(),
            Some("0"),
            "Start at page 0"
        );
        assert_eq!(RunField::PageCount.page_text(2, 9, 1).as_deref(), Some("9"));
        let section = RunField::SectionPage { first_page: 2 };
        assert_eq!(section.page_text(3, 9, 1).as_deref(), Some("2"));
        // A stored start after the page itself (our layout ran shorter) counts from 1.
        assert_eq!(section.page_text(0, 9, 1).as_deref(), Some("1"));
        assert_eq!(RunField::NoteAnchor { number: 1 }.page_text(0, 1, 1), None);
    }

    #[test]
    fn note_anchors_are_not_page_fields() {
        assert!(RunField::PageNumber.is_page_field());
        assert!(RunField::SectionPage { first_page: 1 }.is_page_field());
        assert!(!RunField::NoteAnchor { number: 1 }.is_page_field());
    }

    #[test]
    fn placeholders_are_as_wide_as_the_stored_count() {
        assert_eq!(placeholder(0), "0");
        assert_eq!(placeholder(9), "0");
        assert_eq!(placeholder(12), "00");
    }
}
