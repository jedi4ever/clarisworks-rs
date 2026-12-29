//! Plain text in libmwaw's reading order: the text pieces the zone graph
//! yields (`crate::layout`, ADR 0014) joined and decoded. Footnote marks
//! `[n]` and notes come from the reading order; merge fields print as
//! `«name»`; control bytes follow `ClarisWksText::sendText`. Rules:
//! `docs/format/text-content.md`, `docs/format/text-tokens.md`.

use crate::layout::TextPiece;
use crate::run_decoding::decode_runs;
use crate::{Document, Encoding};

const PARAGRAPH_END: u8 = 0x0d;
const PAGE_BREAK: u8 = 0x0b;
const LINE_BREAK: u8 = 0x0a;
const TAB: u8 = 0x09;

/// Joins `pieces` into text; [`TextPiece::Break`] starts a new line
/// unless the text already ends with one.
#[must_use]
pub fn render_pieces(doc: &Document, pieces: &[TextPiece], encoding: Encoding) -> String {
    let mut out = String::new();
    for piece in pieces {
        let text = match piece {
            TextPiece::Zone { zone_id, range } => {
                let Some(frame) = doc.text_frames.iter().find(|frame| frame.zone_id == *zone_id) else {
                    continue;
                };
                let Some(bytes) = frame.text.get(range.clone()) else {
                    continue;
                };
                // The zone's final paragraph end is not printed.
                let at_end = range.end == frame.text.len();
                let bytes = if at_end {
                    bytes.strip_suffix(&[PARAGRAPH_END]).unwrap_or(bytes)
                } else {
                    bytes
                };
                let start = range.start;
                render_bytes_with(bytes, |a, b| {
                    decode_runs(doc, frame, start + a, start + b, encoding)
                })
            }
            TextPiece::Literal(text) => text.clone(),
            TextPiece::Field(name) => format!("\u{ab}{}\u{bb}", encoding.decode(name)),
            TextPiece::Break => {
                if !out.is_empty() && !out.ends_with('\n') {
                    out.push('\n');
                }
                continue;
            }
        };
        out.push_str(&text);
    }
    while out.ends_with('\n') {
        out.pop();
    }
    out
}

/// Decodes text bytes: paragraph ends and page breaks become line breaks,
/// tabs and line breaks stay, other control bytes (date, time and page
/// fields, footnote and graphic anchors, optional hyphens, column and
/// section breaks) print nothing.
#[cfg(test)]
fn render_bytes(text: &[u8], encoding: Encoding) -> String {
    render_bytes_with(text, |a, b| encoding.decode(&text[a..b]))
}

/// [`render_bytes`] with `decode(from, to)` decoding the text between
/// control bytes (per character run, for Symbol fonts).
fn render_bytes_with(text: &[u8], decode: impl Fn(usize, usize) -> String) -> String {
    let mut out = String::new();
    let mut plain_from = 0;
    for (at, &byte) in text.iter().enumerate() {
        if byte >= 0x20 {
            continue;
        }
        out.push_str(&decode(plain_from, at));
        plain_from = at + 1;
        match byte {
            PARAGRAPH_END | PAGE_BREAK | LINE_BREAK => out.push('\n'),
            TAB => out.push('\t'),
            _ => {}
        }
    }
    out.push_str(&decode(plain_from, text.len()));
    out
}

#[cfg(test)]
mod tests {
    use super::render_bytes;
    use crate::Encoding;

    #[test]
    fn drops_control_markers_but_keeps_layout_characters() {
        assert_eq!(render_bytes(b"a\x06b\tc\re", Encoding::MacRoman), "ab\tc\ne");
    }

    #[test]
    fn turns_page_breaks_into_line_breaks() {
        assert_eq!(render_bytes(b"one.\x0btwo", Encoding::MacRoman), "one.\ntwo");
    }
}
