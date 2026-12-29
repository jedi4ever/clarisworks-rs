//! A text frame as Markdown paragraphs: the frame's bytes split at paragraph ends, its
//! character runs as styled text, its tokens as footnote references, field names and
//! pictures.
//!
//! The split follows `build::text_runs` and `docs/format/text-content.md`: CR (0x0d) and
//! page breaks (0x0b) end a paragraph, so do column (0x01) and section (0x0c) breaks without
//! a token; a final CR is dropped. LF (0x0a) is a line break inside the paragraph, tab stays.
//! Other control bytes are tokens: a footnote anchor becomes [`Inline::NoteRef`], a merge
//! field its `«name»`, an inline graphic the pictures it holds; date, time and page fields
//! show nothing (as in `cwk text`).

use super::links::MarkState;
use super::pictures::inline_pictures;
pub use super::pieces::{Face, Inline, MdParagraph};
use crate::build::{hooks, run_style};
use crate::links::mark_edges;
use clarisworks::{decode_runs, Document, Encoding, Generation, TextFrame, TokenKind};

const PARAGRAPH_END: u8 = 0x0d;
const PAGE_BREAK: u8 = 0x0b;
const COLUMN_BREAK: u8 = 0x01;
const SECTION_BREAK: u8 = 0x0c;
const LINE_BREAK: u8 = 0x0a;
const TAB: u8 = 0x09;

/// The frame's paragraphs.
#[must_use]
pub fn frame_paragraphs(doc: &Document, frame: &TextFrame, encoding: Encoding) -> Vec<MdParagraph> {
    let text = frame.text.strip_suffix(&[PARAGRAPH_END]).unwrap_or(&frame.text);
    if text.is_empty() {
        return Vec::new();
    }
    let mut paragraphs = Vec::new();
    let mut start = 0;
    for (index, &byte) in text.iter().enumerate() {
        if ends_paragraph(frame, index, byte) {
            paragraphs.push(paragraph(doc, frame, encoding, start..index));
            start = index + 1;
        }
    }
    paragraphs.push(paragraph(doc, frame, encoding, start..text.len()));
    paragraphs
}

fn ends_paragraph(frame: &TextFrame, index: usize, byte: u8) -> bool {
    let soft_break = matches!(byte, COLUMN_BREAK | SECTION_BREAK)
        && !frame.tokens.iter().any(|t| t.position as usize == index);
    byte == PARAGRAPH_END || byte == PAGE_BREAK || soft_break
}

fn paragraph(
    doc: &Document,
    frame: &TextFrame,
    encoding: Encoding,
    range: std::ops::Range<usize>,
) -> MdParagraph {
    let mut inlines: Vec<Inline> = Vec::new();
    let mut piece_start = range.start;
    let mut marks = MarkState::default();
    let edges = mark_edges(doc, frame);
    let push_text = |inlines: &mut Vec<Inline>, from: usize, to: usize| {
        if from >= to {
            return;
        }
        let text = decode_runs(doc, frame, from, to, encoding);
        let (face, size) = face_at(doc, frame, from);
        push(inlines, Inline::Text { text, face, size });
    };
    for offset in range.clone() {
        let byte = frame.text[offset];
        let at_edge = edges.binary_search(&offset).is_ok();
        let starts_run = offset > range.start && frame.runs.iter().any(|r| r.start as usize == offset);
        let is_control = byte < 0x20 && byte != TAB;
        if starts_run || is_control || at_edge {
            push_text(&mut inlines, piece_start, offset);
            piece_start = offset;
        }
        if at_edge || offset == range.start {
            marks.update(&mut inlines, doc, frame, offset);
        }
        if is_control {
            if byte == LINE_BREAK {
                inlines.push(Inline::LineBreak);
            } else if let Some(inline) = token_inline(doc, frame, offset, encoding) {
                push(&mut inlines, inline);
            }
            piece_start = offset + 1;
        }
    }
    push_text(&mut inlines, piece_start, range.end);
    marks.finish(&mut inlines);
    MdParagraph {
        inlines,
        format: hooks::paragraph_format(doc, frame, range.start),
        style_name: style_name(doc, frame, range.start, encoding),
        list: crate::build::ruler_at(&doc.rulers, frame, range.start).and_then(|ruler| ruler.list),
    }
}

/// Appends `inline`, merging text with the same face and size into the previous piece.
fn push(inlines: &mut Vec<Inline>, inline: Inline) {
    if let (
        Some(Inline::Text { text, face, size }),
        Inline::Text {
            text: more,
            face: f,
            size: s,
        },
    ) = (inlines.last_mut(), &inline)
    {
        if face == f && (*size - s).abs() < f32::EPSILON {
            text.push_str(more);
            return;
        }
    }
    inlines.push(inline);
}

/// What the token at `offset` shows; `None` for tokens that show nothing here.
fn token_inline(doc: &Document, frame: &TextFrame, offset: usize, encoding: Encoding) -> Option<Inline> {
    let token = frame.tokens.iter().find(|t| t.position as usize == offset)?;
    match &token.kind {
        TokenKind::Footnote { zone_id } => Some(Inline::NoteRef(*zone_id)),
        TokenKind::Field { name } => {
            let (face, size) = face_at(doc, frame, offset);
            let text = format!("\u{ab}{}\u{bb}", encoding.decode(name));
            Some(Inline::Text { text, face, size })
        }
        TokenKind::Graphic { zone_id } => {
            let pictures = inline_pictures(doc, *zone_id);
            (!pictures.is_empty()).then_some(Inline::Pictures(pictures))
        }
        _ => None,
    }
}

fn face_at(doc: &Document, frame: &TextFrame, offset: usize) -> (Face, f32) {
    let run = frame
        .runs
        .iter()
        .take_while(|run| run.start as usize <= offset)
        .last();
    let Some(run) = run else {
        return (Face::default(), 12.0);
    };
    let style = run_style(doc, run);
    let face = Face {
        bold: style.bold,
        italic: style.italic,
        underline: style.underline,
        strike: style.strike_through,
    };
    (face, style.size)
}

/// HOOK(named styles): the name of the paragraph's style, when its paragraph run's lookup id
/// names a style directly (`StyleSheet::style_name`; v4–6). libmwaw also names a style through
/// its parent ruler style, which the parsed model does not keep yet.
fn style_name(doc: &Document, frame: &TextFrame, start: usize, encoding: Encoding) -> Option<String> {
    let run = frame
        .paragraphs
        .iter()
        .take_while(|p| p.start as usize <= start)
        .last()?;
    if matches!(
        doc.header.generation,
        Generation::ClarisWorks1 | Generation::ClarisWorks2To3
    ) {
        return None;
    }
    doc.styles
        .style_name(run.style_ref)
        .map(|name| encoding.decode(name))
}

#[cfg(test)]
#[path = "paragraphs_test.rs"]
mod tests;
