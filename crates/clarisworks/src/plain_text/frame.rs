//! Renders one text frame: decodes the text between control bytes and
//! replaces token positions with what the token stands for.

use super::Renderer;
use crate::{FramePosition, TextFrame, TokenKind};
use std::collections::BTreeMap;

const PARAGRAPH_END: u8 = 0x0d;
const PAGE_BREAK: u8 = 0x0b;
const LINE_BREAK: u8 = 0x0a;
const TAB: u8 = 0x09;

pub fn render(renderer: &mut Renderer, frame: &TextFrame) -> String {
    let text = frame.text.strip_suffix(&[PARAGRAPH_END]).unwrap_or(&frame.text);
    let mut tokens: BTreeMap<usize, Vec<&TokenKind>> = BTreeMap::new();
    for token in &frame.tokens {
        tokens
            .entry(token.position as usize)
            .or_default()
            .push(&token.kind);
    }
    let mut out = String::new();
    let mut notes: Vec<String> = Vec::new();
    let mut plain_from = 0;
    for (at, &byte) in text.iter().enumerate() {
        let here = tokens.get(&at);
        if here.is_none() && byte >= 0x20 {
            continue;
        }
        out.push_str(&renderer.decode_span(frame, plain_from, at));
        plain_from = at + 1;
        for kind in here.into_iter().flatten() {
            token(renderer, kind, &mut out, &mut notes);
        }
        if byte >= 0x20 {
            plain_from = at; // a token on a printable byte keeps the byte
        } else if here.is_none() {
            control(byte, &mut out, &mut notes); // a token's own control byte is not printed
        }
    }
    out.push_str(&renderer.decode_span(frame, plain_from, text.len()));
    if !notes.is_empty() {
        out.push('\n');
        flush_notes(&mut out, &mut notes);
        out.pop();
    }
    out
}

/// Control bytes outside tokens (libmwaw `sendText`): paragraph end and
/// page break end the line, tab and line break stay, the rest (date,
/// time and page fields, footnote index, optional hyphen, column and
/// section breaks) print nothing in plain text.
fn control(byte: u8, out: &mut String, notes: &mut Vec<String>) {
    match byte {
        PARAGRAPH_END => {
            out.push('\n');
            flush_notes(out, notes);
        }
        PAGE_BREAK | LINE_BREAK => out.push('\n'),
        TAB => out.push('\t'),
        _ => {}
    }
}

fn flush_notes(out: &mut String, notes: &mut Vec<String>) {
    for note in notes.drain(..) {
        out.push_str(&note);
        out.push('\n');
    }
}

fn token(renderer: &mut Renderer, kind: &TokenKind, out: &mut String, notes: &mut Vec<String>) {
    match kind {
        TokenKind::Footnote { zone_id } => {
            let frames = renderer.frames;
            let Some(note) = frames
                .iter()
                .find(|f| f.zone_id == *zone_id && f.position == FramePosition::Footnote)
            else {
                return;
            };
            renderer.footnotes += 1;
            let number = renderer.footnotes;
            out.push('[');
            out.push_str(&number.to_string());
            out.push(']');
            let text = renderer.frame(note);
            notes.push(format!("[{number}] {text}"));
        }
        TokenKind::Graphic { zone_id } => out.push_str(&renderer.inline_graphic(*zone_id)),
        TokenKind::Field { name } => {
            out.push('\u{ab}');
            out.push_str(&renderer.encoding.decode(name));
            out.push('\u{bb}');
        }
        // Page fields are printed by the page layout, not stored as text.
        TokenKind::PageNumber
        | TokenKind::SectionNumber
        | TokenKind::SectionPageNumber
        | TokenKind::PageCount
        | TokenKind::Unknown(_) => {}
    }
}

#[cfg(test)]
mod tests {
    use super::super::Renderer;
    use crate::{Encoding, FramePosition, TextFrame};

    fn render(text: &[u8]) -> String {
        let frame = TextFrame {
            offset: 0,
            zone_id: 1,
            position: FramePosition::Main,
            text: text.to_vec(),
            runs: vec![],
            tokens: vec![],
            paragraphs: vec![],
        };
        let frames = [frame];
        super::render(&mut Renderer::new(&frames, &[], Encoding::MacRoman), &frames[0])
    }

    #[test]
    fn drops_control_markers_but_keeps_layout_characters() {
        assert_eq!(render(b"a\x06b\tc\re\r"), "ab\tc\ne");
    }

    #[test]
    fn turns_page_breaks_into_line_breaks() {
        assert_eq!(render(b"one.\x0btwo"), "one.\ntwo");
    }
}
