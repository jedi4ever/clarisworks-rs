//! A text frame's raw bytes and character runs as styled paragraphs.
//!
//! CR (0x0d) ends a paragraph, 0x0b ends it and starts a new page, a final CR is dropped
//! (`docs/format/text-content.md`). Column (0x01) and section (0x0c) breaks without a token
//! end the paragraph too: the single-column flow has no columns, and how a section starts is
//! not parsed. Tab and LF stay; other control bytes are tokens, whose
//! text comes from [`hooks::token_text`]. Each run's bytes are decoded separately, so run
//! boundaries survive multi-byte encodings.

use super::hooks::{self, PageNumbers};
use super::inline_objects::inline_graphic;
use super::list_labels::{prepend_label, ListCounter};
use super::run_font::run_font_name;
use super::sections::section_start;
use crate::fonts::{width_for_font_name, MacFont};
use crate::inline_object::OBJECT_CHARACTER;
use crate::links::{mark_edges, marks_at};
use crate::style::{Paragraph, StyledText, TextStyle};
use clarisworks::{CharRun, Document, Encoding, TextFrame};

const PARAGRAPH_END: u8 = 0x0d;
const PAGE_BREAK: u8 = 0x0b;
const COLUMN_BREAK: u8 = 0x01;
const SECTION_BREAK: u8 = 0x0c;
/// Text size when a run stores 0.
const DEFAULT_SIZE: f32 = 12.0;

/// Splits `frame` into paragraphs with styles from its runs and the hooks.
#[must_use]
pub fn frame_paragraphs(doc: &Document, frame: &TextFrame, encoding: Encoding) -> Vec<Paragraph> {
    frame_paragraphs_on_page(doc, frame, encoding, None)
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
    let text = frame.text.strip_suffix(&[PARAGRAPH_END]).unwrap_or(&frame.text);
    if text.is_empty() {
        return Vec::new();
    }
    let context = Context {
        doc,
        frame,
        encoding,
        pages,
    };
    let mut paragraphs = Vec::new();
    let mut start = 0;
    let mut page_break_before = false;
    let mut column_break_before = false;
    let mut lists = ListCounter::default();
    for (index, &byte) in text.iter().enumerate() {
        if ends_paragraph(frame, index, byte) {
            let mut done = paragraph(&context, start..index, page_break_before);
            if let Some(label) = lists.next_label(doc, frame, start) {
                prepend_label(&mut done, &label);
            }
            done.column_break_before = column_break_before;
            paragraphs.push(done);
            page_break_before = byte == PAGE_BREAK;
            column_break_before = matches!(byte, COLUMN_BREAK | SECTION_BREAK);
            start = index + 1;
        }
    }
    let mut last = paragraph(&context, start..text.len(), page_break_before);
    if let Some(label) = lists.next_label(doc, frame, start) {
        prepend_label(&mut last, &label);
    }
    last.column_break_before = column_break_before;
    paragraphs.push(last);
    paragraphs
}

/// Whether byte `index` (value `byte`) of `frame` ends a paragraph.
fn ends_paragraph(frame: &TextFrame, index: usize, byte: u8) -> bool {
    let soft_break = matches!(byte, COLUMN_BREAK | SECTION_BREAK)
        && !frame.tokens.iter().any(|t| t.position as usize == index);
    byte == PARAGRAPH_END || byte == PAGE_BREAK || soft_break
}

/// What every paragraph of one frame needs.
#[derive(Clone, Copy)]
struct Context<'a> {
    doc: &'a Document,
    frame: &'a TextFrame,
    encoding: Encoding,
    pages: Option<PageNumbers>,
}

fn paragraph(context: &Context, range: std::ops::Range<usize>, page_break_before: bool) -> Paragraph {
    let Context {
        doc,
        frame,
        encoding,
        pages,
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
            Some(last) if last.style == style && last.inline.is_none() => last.text.push_str(&text),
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
                encoding.decode(&frame.text[piece_start..offset]),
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
                });
            } else if let Some(text) = hooks::token_text(doc, frame, offset, byte, encoding, pages) {
                push(&mut runs, text, offset);
            }
            piece_start = offset + 1;
        }
    }
    push(
        &mut runs,
        encoding.decode(&frame.text[piece_start..range.end]),
        piece_start,
    );
    Paragraph {
        runs,
        format: hooks::paragraph_format(doc, frame, range.start),
        page_break_before,
        column_break_before: false,
        empty_style: style_at(doc, frame, range.start),
        section: section_start(&frame.sections, range.start),
    }
}

/// The style of the run covering byte `offset` (the last run starting at or before it),
/// with the link and bookmark over that byte.
fn style_at(doc: &Document, frame: &TextFrame, offset: usize) -> TextStyle {
    let style = frame
        .runs
        .iter()
        .take_while(|run| run.start as usize <= offset)
        .last()
        .map_or_else(TextStyle::default, |run| run_style(doc, run));
    let marks = marks_at(doc, frame, offset);
    TextStyle {
        link: marks.link,
        bookmark: marks.bookmark,
        ..style
    }
}

/// Face bits, size, family and colour of one character run.
#[must_use]
pub fn run_style(doc: &Document, run: &CharRun) -> TextStyle {
    TextStyle {
        family: hooks::font_family(doc, run),
        bold: run.face.bold(),
        italic: run.face.italic(),
        underline: run.face.underline(),
        strike_through: run.face.strike_through(),
        size: if run.size == 0 {
            DEFAULT_SIZE
        } else {
            f32::from(run.size)
        },
        color: hooks::run_color(doc, run),
        width: run_width(doc, run),
        mac_font: run_font_name(doc, run).and_then(|name| MacFont::from_name(&name)),
        link: None,
        bookmark: None,
    }
}

/// Horizontal glyph scale for the run's font name (narrow designs; 1 otherwise).
fn run_width(doc: &Document, run: &CharRun) -> f32 {
    run_font_name(doc, run).map_or(1.0, |name| width_for_font_name(&name))
}
