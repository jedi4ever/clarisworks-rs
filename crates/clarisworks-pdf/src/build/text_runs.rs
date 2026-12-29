//! A text frame's raw bytes and character runs as styled paragraphs.
//!
//! CR (0x0d) ends a paragraph, 0x0b ends it and starts a new page, a final CR is dropped
//! (`docs/format/text-content.md`). Tab and LF stay; other control bytes are tokens, whose
//! text comes from [`hooks::token_text`]. Each run's bytes are decoded separately, so run
//! boundaries survive multi-byte encodings.

use super::hooks;
use crate::style::{Paragraph, StyledText, TextStyle};
use clarisworks::{CharRun, Document, Encoding, TextFrame};

const PARAGRAPH_END: u8 = 0x0d;
const PAGE_BREAK: u8 = 0x0b;
/// Text size when a run stores 0.
const DEFAULT_SIZE: f32 = 12.0;

/// Splits `frame` into paragraphs with styles from its runs and the hooks.
#[must_use]
pub fn frame_paragraphs(doc: &Document, frame: &TextFrame, encoding: Encoding) -> Vec<Paragraph> {
    let text = frame.text.strip_suffix(&[PARAGRAPH_END]).unwrap_or(&frame.text);
    if text.is_empty() {
        return Vec::new();
    }
    let mut paragraphs = Vec::new();
    let mut start = 0;
    let mut page_break_before = false;
    for (index, &byte) in text.iter().enumerate() {
        if byte == PARAGRAPH_END || byte == PAGE_BREAK {
            paragraphs.push(paragraph(doc, frame, encoding, start..index, page_break_before));
            page_break_before = byte == PAGE_BREAK;
            start = index + 1;
        }
    }
    paragraphs.push(paragraph(
        doc,
        frame,
        encoding,
        start..text.len(),
        page_break_before,
    ));
    paragraphs
}

fn paragraph(
    doc: &Document,
    frame: &TextFrame,
    encoding: Encoding,
    range: std::ops::Range<usize>,
    page_break_before: bool,
) -> Paragraph {
    let mut runs: Vec<StyledText> = Vec::new();
    let mut piece_start = range.start;
    let push = |runs: &mut Vec<StyledText>, text: String, at: usize| {
        if text.is_empty() {
            return;
        }
        let style = style_at(doc, frame, at);
        match runs.last_mut() {
            Some(last) if last.style == style => last.text.push_str(&text),
            _ => runs.push(StyledText { text, style }),
        }
    };
    for offset in range.clone() {
        let byte = frame.text[offset];
        let starts_run = offset > range.start && frame.runs.iter().any(|r| r.start as usize == offset);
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
            if let Some(text) = hooks::token_text(doc, frame, offset, byte) {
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
        empty_style: style_at(doc, frame, range.start),
    }
}

/// The style of the run covering byte `offset` (the last run starting at or before it).
fn style_at(doc: &Document, frame: &TextFrame, offset: usize) -> TextStyle {
    frame
        .runs
        .iter()
        .take_while(|run| run.start as usize <= offset)
        .last()
        .map_or_else(TextStyle::default, |run| run_style(doc, run))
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
    }
}
