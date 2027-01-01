//! Which paragraph carries a page's placed objects. Word anchors an object to a paragraph and
//! positions it on that paragraph's page, so each page's objects go to the first paragraph
//! piece our own layout puts on that page (the body flowed as the PDF flows it). The pieces
//! AppleWorks' saved layout cut at page starts are joined back into whole paragraphs, except
//! where a cut is the only paragraph start on a page with objects; pages past the text get
//! empty paragraphs after page breaks.

use super::page_items::Placed;
use super::runs::RunConverter;
use crate::docx::model::{Block, Para};
use clarisworks_render::internals::layout::{flow_paragraphs, PageCursor, TextMeasure};
use clarisworks_render::model::Rect;
use clarisworks_render::style::Paragraph;
use std::collections::HashMap;

/// A body paragraph piece on its way to Word.
#[derive(Debug, Clone)]
pub struct Piece {
    /// The renderer's paragraph (ruler, runs, breaks, section).
    pub paragraph: Paragraph,
    /// A ready Word paragraph used instead of converting `paragraph` (pictures in the flow).
    pub para: Option<Para>,
    /// The 0-based page our layout puts its first line on.
    pub page: usize,
    /// The placed objects anchored to it.
    pub anchors: Vec<Placed>,
}

impl Piece {
    /// A piece for `paragraph`.
    #[must_use]
    pub fn new(paragraph: Paragraph) -> Self {
        Piece {
            paragraph,
            para: None,
            page: 0,
            anchors: Vec::new(),
        }
    }

    /// This piece written as `para`.
    #[must_use]
    pub fn with_para(mut self, para: Para) -> Self {
        self.para = Some(para);
        self
    }
}

/// Sets each piece's page and gives every page's objects to a piece on that page.
pub fn anchor_pages(
    pieces: &mut Vec<Piece>,
    by_page: &mut HashMap<usize, Vec<Placed>>,
    measure: &dyn TextMeasure,
    content: Rect,
) {
    let mut cursor = PageCursor::new(content);
    for piece in pieces.iter_mut() {
        let lines = flow_paragraphs(std::slice::from_ref(&piece.paragraph), measure, &mut cursor);
        piece.page = lines.first().map_or(cursor.page(), |(page, _)| *page);
    }
    let mut pages: Vec<usize> = by_page.keys().copied().collect();
    pages.sort_unstable();
    for page in pages {
        let objects = by_page.remove(&page).unwrap_or_default();
        if pieces.is_empty() {
            pieces.push(Piece::new(Paragraph::default()));
        }
        while let Some(last) = pieces.last().map(|p| p.page).filter(|&last| last < page) {
            let mut empty = Piece::new(Paragraph {
                page_break_before: true,
                ..Paragraph::default()
            });
            empty.page = last + 1;
            pieces.push(empty);
        }
        let index = pieces
            .iter()
            .position(|p| p.page == page)
            .or_else(|| pieces.iter().rposition(|p| p.page < page))
            .unwrap_or(0);
        pieces[index].anchors.extend(objects);
    }
}

/// The pieces joined into Word paragraphs: (the first piece's paragraph, the Word paragraph,
/// the floating tables to write before it).
#[must_use]
pub fn merge_pieces(pieces: Vec<Piece>, converter: &RunConverter) -> Vec<(Paragraph, Para, Vec<Block>)> {
    let mut merged: Vec<(Paragraph, Para, Vec<Block>)> = Vec::new();
    let mut continues = false;
    for piece in pieces {
        let mut para = piece
            .para
            .unwrap_or_else(|| converter.paragraph(&piece.paragraph));
        let mut tables = Vec::new();
        for placed in piece.anchors.iter().cloned() {
            match placed {
                Placed::Object(object) => para.anchored.push(object),
                Placed::Table(table) => tables.push(Block::Table(table)),
            }
        }
        let joins = continues && piece.anchors.is_empty() && !merged.is_empty();
        continues = piece.paragraph.stored.continues;
        if joins {
            if let Some((_, previous, _)) = merged.last_mut() {
                previous.runs.extend(para.runs);
                continue;
            }
        }
        merged.push((piece.paragraph, para, tables));
    }
    merged
}

#[cfg(test)]
#[path = "flow_anchors_test.rs"]
mod tests;
