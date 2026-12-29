//! Page-anchored pictures between the body paragraphs (ADR 0028): each picture the page
//! layout places goes after the last body paragraph that starts above it on its page (or
//! on an earlier page), before the first paragraph when none does. Paragraph places come
//! from the PDF body flow (`build::body_paragraph_places`), picture places from
//! `Document::layout`. Pictures an inline token shows stay at their token.

use super::blocks::render_paragraphs;
use super::headings::HeadingGuess;
use super::inline::InlineContext;
use super::paragraphs::MdParagraph;
use super::pictures::inline_pictures;
use crate::build::body_paragraph_places;
use crate::fonts::FontSet;
use clarisworks::{Document, Encoding, ObjectKind, PictureKind, TextFrame, TokenKind};
use std::collections::BTreeMap;

/// Pictures (indexes into `Document::pictures`) to write before the first body paragraph
/// and after given paragraphs.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PicturePlaces {
    /// Pictures written before the first body paragraph.
    pub before: Vec<usize>,
    /// Pictures written after the paragraph with the given index.
    pub after: BTreeMap<usize, Vec<usize>>,
}

/// A picture on a page: its index, 0-based page and top edge.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PagePicture {
    /// Index into `Document::pictures`.
    pub index: usize,
    /// The 0-based page the picture is on.
    pub page: usize,
    /// The picture's top edge on its page, in points.
    pub top: f32,
}

/// Places the page-anchored pictures of `doc` among the paragraphs of its body `frame`.
#[must_use]
pub fn page_picture_places(doc: &Document, frame: &TextFrame, encoding: Encoding) -> PicturePlaces {
    let pictures = page_pictures(doc);
    if pictures.is_empty() {
        return PicturePlaces::default();
    }
    let Some(fonts) = FontSet::bundled() else {
        return PicturePlaces::default();
    };
    assign(&body_paragraph_places(doc, frame, encoding, &fonts), &pictures)
}

/// Every embedded picture the layout places (first place only), not shown inline, in page
/// order then top to bottom.
fn page_pictures(doc: &Document) -> Vec<PagePicture> {
    let inline: Vec<usize> = doc
        .text_frames
        .iter()
        .flat_map(|f| &f.tokens)
        .filter_map(|t| match t.kind {
            TokenKind::Graphic { zone_id } => Some(inline_pictures(doc, zone_id)),
            _ => None,
        })
        .flatten()
        .collect();
    let mut found: Vec<PagePicture> = Vec::new();
    for page in doc.layout() {
        for placed in &page.objects {
            let (ObjectKind::Picture { data_offset } | ObjectKind::QuickTime { data_offset }) =
                placed.object.kind
            else {
                continue;
            };
            let index = doc.pictures.iter().position(|p| Some(p.offset) == data_offset);
            let Some(index) = index.filter(|&i| doc.pictures[i].kind == PictureKind::Embedded) else {
                continue;
            };
            if inline.contains(&index) || found.iter().any(|p| p.index == index) {
                continue;
            }
            found.push(PagePicture {
                index,
                page: usize::from(page.number.saturating_sub(1)),
                top: placed.bounds.top,
            });
        }
    }
    found.sort_by(|a, b| {
        (a.page, a.top)
            .partial_cmp(&(b.page, b.top))
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    found
}

/// Each picture after the last paragraph that starts at or above it (`paragraphs`: page and
/// top of each paragraph, `None` when it has no line).
#[must_use]
pub fn assign(paragraphs: &[Option<(usize, f32)>], pictures: &[PagePicture]) -> PicturePlaces {
    let mut places = PicturePlaces::default();
    for picture in pictures {
        let above = paragraphs.iter().rposition(|place| {
            place.is_some_and(|(page, top)| {
                page < picture.page || (page == picture.page && top <= picture.top)
            })
        });
        match above {
            Some(paragraph) => places.after.entry(paragraph).or_default().push(picture.index),
            None => places.before.push(picture.index),
        }
    }
    places
}

/// The paragraphs as blocks with the placed pictures between them (each written once, by
/// `context.picture`).
pub fn render_placed(
    paragraphs: &[MdParagraph],
    places: &PicturePlaces,
    guess: Option<&HeadingGuess>,
    context: &mut InlineContext,
) -> Vec<String> {
    let mut blocks: Vec<String> = places
        .before
        .iter()
        .filter_map(|&i| (context.picture)(i))
        .collect();
    let mut start = 0;
    for (&after, pictures) in &places.after {
        let end = (after + 1).min(paragraphs.len());
        if end > start {
            blocks.extend(render_paragraphs(&paragraphs[start..end], guess, context));
            start = end;
        }
        blocks.extend(pictures.iter().filter_map(|&i| (context.picture)(i)));
    }
    blocks.extend(render_paragraphs(&paragraphs[start..], guess, context));
    blocks
}

#[cfg(test)]
#[path = "placement_test.rs"]
mod tests;
