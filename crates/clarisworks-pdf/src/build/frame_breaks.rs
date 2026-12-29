//! What a chain of linked frames needs to know about the text ahead (`linked_frames`):
//! how many paragraphs from each one on start a frame of their own, and how many pages
//! hold text.

use super::PlacedItem;
use crate::model::RenderItem;
use crate::style::Paragraph;

/// For every paragraph index, how many paragraphs from there on `start` a frame (one entry
/// more than there are paragraphs).
pub fn starts_from(paragraphs: &[Paragraph], start: impl Fn(&Paragraph) -> bool) -> Vec<usize> {
    let mut counts = vec![0; paragraphs.len() + 1];
    for (index, paragraph) in paragraphs.iter().enumerate().rev() {
        counts[index] = counts[index + 1] + usize::from(start(paragraph));
    }
    counts
}

/// The frame AppleWorks put each paragraph in (counting the saved column starts so far),
/// when the paragraphs come from a saved layout of exactly `frame_count` frames; else `None`.
#[must_use]
pub fn saved_frames(paragraphs: &[Paragraph], frame_count: usize) -> Option<Vec<usize>> {
    if !paragraphs.first()?.stored.saved_layout {
        return None;
    }
    let mut frame = 0usize;
    let frames: Vec<usize> = paragraphs
        .iter()
        .map(|p| {
            frame += usize::from(p.stored.columns);
            frame
        })
        .collect();
    (frame + 1 == frame_count).then_some(frames)
}

/// Pages (counted from the first) up to the last one holding visible text.
#[must_use]
pub fn pages_with_text(items: &[PlacedItem]) -> usize {
    items
        .iter()
        .filter(|item| match &item.item {
            RenderItem::TextBlock(block) => block
                .lines
                .iter()
                .any(|line| line.segments.iter().any(|s| !s.text.trim().is_empty())),
            _ => false,
        })
        .map(|item| item.page + 1)
        .max()
        .unwrap_or(0)
}
