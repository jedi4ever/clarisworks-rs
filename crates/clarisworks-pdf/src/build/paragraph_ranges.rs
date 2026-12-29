//! Where a text frame's paragraphs start and end, and the pieces AppleWorks' saved column
//! starts cut them into (ADR 0029).
//!
//! CR (0x0d) ends a paragraph, 0x0b ends it and starts a new page; column (0x01) and section
//! (0x0c) breaks without a token end it too. The body frame saves where each page column
//! starts (`TextFrame::stored_columns`); a start inside a paragraph cuts it in two pieces, so
//! layout can begin that column at the same character AppleWorks did.

use crate::style::StoredBreak;
use clarisworks::{FramePosition, TextFrame};
use std::ops::Range;

const PARAGRAPH_END: u8 = 0x0d;
const PAGE_BREAK: u8 = 0x0b;
const COLUMN_BREAK: u8 = 0x01;
const SECTION_BREAK: u8 = 0x0c;

/// One paragraph, or a piece of one, of a frame's text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Piece {
    /// Byte range in the frame text (without the ending break byte).
    pub range: Range<usize>,
    pub page_break_before: bool,
    pub column_break_before: bool,
    /// Saved column start and continuation flags.
    pub stored: StoredBreak,
    /// The piece goes on from the previous one (no first-line indent, space or label).
    pub continuation: bool,
}

/// The paragraphs of `text` (the frame text without its final CR).
#[must_use]
pub fn paragraph_ranges(frame: &TextFrame, text: &[u8]) -> Vec<Piece> {
    let mut pieces = Vec::new();
    let mut start = 0;
    let (mut page_break_before, mut column_break_before) = (false, false);
    for (index, &byte) in text.iter().enumerate() {
        if ends_paragraph(frame, index, byte) {
            pieces.push(piece(start..index, page_break_before, column_break_before));
            page_break_before = byte == PAGE_BREAK;
            column_break_before = matches!(byte, COLUMN_BREAK | SECTION_BREAK);
            start = index + 1;
        }
    }
    pieces.push(piece(start..text.len(), page_break_before, column_break_before));
    pieces
}

fn piece(range: Range<usize>, page_break_before: bool, column_break_before: bool) -> Piece {
    Piece {
        range,
        page_break_before,
        column_break_before,
        stored: StoredBreak::default(),
        continuation: false,
    }
}

/// Whether byte `index` (value `byte`) of `frame` ends a paragraph.
fn ends_paragraph(frame: &TextFrame, index: usize, byte: u8) -> bool {
    let soft_break = matches!(byte, COLUMN_BREAK | SECTION_BREAK)
        && !frame.tokens.iter().any(|t| t.position as usize == index);
    byte == PARAGRAPH_END || byte == PAGE_BREAK || soft_break
}

/// Whether `frame` is the body and AppleWorks saved its column layout.
#[must_use]
pub fn has_saved_layout(frame: &TextFrame) -> bool {
    frame.position == FramePosition::Main && !frame.stored_columns.is_empty()
}

/// The saved column starts of a body frame after its first column (empty for other frames).
/// A start repeats when AppleWorks left a column empty.
#[must_use]
pub fn stored_starts(frame: &TextFrame) -> Vec<usize> {
    if frame.position != FramePosition::Main {
        return Vec::new();
    }
    frame
        .stored_columns
        .iter()
        .skip(1)
        .map(|c| c.first_char as usize)
        .collect()
}

/// Cuts `pieces` at each of `starts` (increasing): the piece starting there counts one more
/// saved column, one that holds it is split. Starts past the last piece (the empty line
/// after a final CR) add an empty piece.
#[must_use]
pub fn cut_at_starts(pieces: Vec<Piece>, starts: &[usize]) -> Vec<Piece> {
    let mut out = Vec::with_capacity(pieces.len() + starts.len());
    let mut starts = starts.iter().copied().peekable();
    for mut current in pieces {
        while let Some(&at) = starts.peek() {
            if at > current.range.start && at < current.range.end {
                let mut head = current.clone();
                head.range.end = at;
                head.stored.continues = true;
                out.push(head);
                current = Piece {
                    range: at..current.range.end,
                    continuation: true,
                    ..piece(0..0, false, false)
                };
            } else if at > current.range.start {
                break;
            }
            // At the piece start, or inside the break byte before it.
            current.stored.columns = current.stored.columns.saturating_add(1);
            starts.next();
        }
        out.push(current);
    }
    let end = out.last().map_or(0, |p| p.range.end);
    let rest = starts.count();
    if rest > 0 {
        let mut empty = piece(end..end, false, false);
        empty.stored.columns = u16::try_from(rest).unwrap_or(u16::MAX);
        out.push(empty);
    }
    out
}

#[cfg(test)]
#[path = "paragraph_ranges_test.rs"]
mod tests;
