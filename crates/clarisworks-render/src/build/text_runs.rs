//! A text frame's raw bytes and character runs as styled paragraphs.
//!
//! Paragraph ends come from [`paragraph_ranges`] (a final CR is dropped,
//! `docs/format/text-content.md`); for layout, the body is also cut where AppleWorks saved a
//! page column start (ADR 0029). Tab and LF stay; other control bytes are tokens, whose
//! text comes from [`hooks::token_text`]. Each run's bytes are decoded separately, so run
//! boundaries survive multi-byte encodings, and runs in the Symbol, Zapf Dingbats or
//! Wingdings font get that font's characters (`clarisworks::decode_runs`).

use super::hooks::{self, PageNumbers};
use super::inline_objects::inline_graphic;
use super::list_labels::{prepend_label, ListCounter};
use super::paragraph_ranges::{cut_at_starts, has_saved_layout, paragraph_ranges, stored_starts};
use super::run_style::style_at;
use super::sections::section_start;
use super::tokens::deferred_field;
use crate::inline_object::OBJECT_CHARACTER;
use crate::links::mark_edges;
use crate::style::{Paragraph, StoredBreak, StyledText};
use clarisworks::{decode_runs, Document, Encoding, TextFrame};

const PARAGRAPH_END: u8 = 0x0d;

/// Splits `frame` into paragraphs with styles from its runs and the hooks.
#[must_use]
pub fn frame_paragraphs(doc: &Document, frame: &TextFrame, encoding: Encoding) -> Vec<Paragraph> {
    split_paragraphs(doc, frame, encoding, None, false)
}

/// Like [`frame_paragraphs`], for text the page layout flows: page fields become
/// placeholder runs and footnote marks carry their note (`crate::run_field`).
#[must_use]
pub fn frame_paragraphs_for_layout(doc: &Document, frame: &TextFrame, encoding: Encoding) -> Vec<Paragraph> {
    split_paragraphs(doc, frame, encoding, None, true)
}

/// Like [`frame_paragraphs`], for text laid out on one known page (headers, footers,
/// placed frames), so page-number tokens show.
#[must_use]
pub fn frame_paragraphs_on_page(
    doc: &Document,
    frame: &TextFrame,
    encoding: Encoding,
    pages: Option<PageNumbers>,
) -> Vec<Paragraph> {
    split_paragraphs(doc, frame, encoding, pages, false)
}

fn split_paragraphs(
    doc: &Document,
    frame: &TextFrame,
    encoding: Encoding,
    pages: Option<PageNumbers>,
    deferred: bool,
) -> Vec<Paragraph> {
    let text = frame.text.strip_suffix(&[PARAGRAPH_END]).unwrap_or(&frame.text);
    if text.is_empty() {
        return Vec::new();
    }
    let context = Context {
        doc,
        frame,
        encoding,
        pages,
        deferred,
    };
    let mut pieces = paragraph_ranges(frame, text);
    let saved_layout = deferred && has_saved_layout(frame) && !super::stale_columns::saved_columns_ignored();
    if saved_layout {
        pieces = cut_at_starts(pieces, &stored_starts(frame));
    }
    let mut lists = ListCounter::default();
    let mut paragraphs = Vec::with_capacity(pieces.len());
    for piece in pieces {
        let mut done = paragraph(&context, piece.range.clone(), piece.page_break_before);
        if piece.continuation {
            done.format.first_line_indent = 0.0;
            done.format.space_before = 0.0;
        } else if let Some(label) = lists.next_label(doc, frame, piece.range.start) {
            prepend_label(&mut done, &label);
        }
        if piece.stored.continues {
            done.format.space_after = 0.0;
        }
        done.column_break_before = piece.column_break_before;
        done.stored = piece.stored;
        done.stored.saved_layout = saved_layout;
        paragraphs.push(done);
    }
    paragraphs
}

/// What every paragraph of one frame needs.
#[derive(Clone, Copy)]
struct Context<'a> {
    doc: &'a Document,
    frame: &'a TextFrame,
    encoding: Encoding,
    pages: Option<PageNumbers>,
    /// Page fields and note marks wait for the page ([`frame_paragraphs_for_layout`]).
    deferred: bool,
}

fn paragraph(context: &Context, range: std::ops::Range<usize>, page_break_before: bool) -> Paragraph {
    let Context {
        doc,
        frame,
        encoding,
        pages,
        deferred,
    } = *context;
    let mut runs: Vec<StyledText> = Vec::new();
    let edges = mark_edges(doc, frame);
    let mut piece_start = range.start;
    let push = |runs: &mut Vec<StyledText>, text: String, at: usize| {
        if text.is_empty() {
            return;
        }
        let style = style_at(doc, frame, at);
        match runs.last_mut() {
            Some(last) if last.style == style && last.inline.is_none() && last.field.is_none() => {
                last.text.push_str(&text);
            }
            _ => runs.push(StyledText::plain(text, style)),
        }
    };
    for offset in range.clone() {
        let byte = frame.text[offset];
        let starts_run = offset > range.start
            && (frame.runs.iter().any(|r| r.start as usize == offset)
                || edges.binary_search(&offset).is_ok());
        let is_token = byte < 0x20 && byte != b'\t' && byte != b'\n';
        if starts_run || is_token {
            push(
                &mut runs,
                decode_runs(doc, frame, piece_start, offset, encoding),
                piece_start,
            );
            piece_start = offset;
        }
        if is_token {
            if let Some(object) = inline_graphic(doc, frame, offset, encoding) {
                runs.push(StyledText {
                    text: OBJECT_CHARACTER.to_string(),
                    style: style_at(doc, frame, offset),
                    inline: Some(object),
                    field: None,
                });
            } else if let Some((text, field)) = deferred.then(|| deferred_field(doc, frame, offset)).flatten()
            {
                runs.push(StyledText {
                    field,
                    ..StyledText::plain(text, style_at(doc, frame, offset))
                });
            } else if let Some(text) = hooks::token_text(doc, frame, offset, byte, encoding, pages) {
                push(&mut runs, text, offset);
            }
            piece_start = offset + 1;
        }
    }
    push(
        &mut runs,
        decode_runs(doc, frame, piece_start, range.end, encoding),
        piece_start,
    );
    Paragraph {
        runs,
        format: hooks::paragraph_format(doc, frame, range.start),
        page_break_before,
        column_break_before: false,
        empty_style: style_at(doc, frame, range.start),
        mark_style: (frame.text.get(range.end) == Some(&PARAGRAPH_END))
            .then(|| style_at(doc, frame, range.end)),
        section: section_start(&frame.sections, range.start),
        stored: StoredBreak::default(),
    }
}
