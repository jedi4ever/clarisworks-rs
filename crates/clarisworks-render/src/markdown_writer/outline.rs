//! The headings of a word-processing body with their places, for the PDF outline when the
//! document has no bookmarks (ADR 0028): the Markdown writer's heading detection (named
//! heading styles, then the short-bold-larger guess) over the body paragraphs, placed by
//! the PDF body flow.

use super::headings::{level_from_style_name, HeadingGuess};
use super::paragraphs::frame_paragraphs;
use crate::build::body_paragraph_places;
use crate::fonts::FontSet;
use clarisworks::{Document, DocumentKind, Encoding};

/// One heading: its text, level (1 = `#`), 0-based page and top in whole points.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeadingEntry {
    /// The heading's text.
    pub title: String,
    /// The heading level, 1 = `#`.
    pub level: u8,
    /// The 0-based page the heading is on.
    pub page: usize,
    /// The heading's top edge on its page, in whole points.
    pub top: u32,
}

/// The body's headings in reading order; none for other kinds of document.
#[must_use]
pub fn body_headings(doc: &Document, encoding: Encoding) -> Vec<HeadingEntry> {
    let (Some(frame), Some(fonts)) = (doc.main_text_frame(), FontSet::bundled()) else {
        return Vec::new();
    };
    if doc.header.kind != DocumentKind::WordProcessing {
        return Vec::new();
    }
    let paragraphs = frame_paragraphs(doc, frame, encoding);
    let places = body_paragraph_places(doc, frame, encoding, &fonts);
    if places.len() != paragraphs.len() {
        return Vec::new();
    }
    let refs: Vec<_> = paragraphs.iter().collect();
    let guess = HeadingGuess::new(&refs);
    let mut headings = Vec::new();
    for (paragraph, place) in paragraphs.iter().zip(places) {
        let named = paragraph.style_name.as_deref().and_then(level_from_style_name);
        let level = named.or_else(|| guess.level(paragraph));
        let title = paragraph.plain().split_whitespace().collect::<Vec<_>>().join(" ");
        if let (Some(level), Some((page, top))) = (level, place) {
            // Saturating float-to-int cast of a non-negative top (a few hundred points).
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
            let top = top.max(0.0).round() as u32;
            if !title.is_empty() {
                headings.push(HeadingEntry {
                    title,
                    level,
                    page,
                    top,
                });
            }
        }
    }
    headings
}
