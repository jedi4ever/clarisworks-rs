//! Decoding a frame's text run by run: bytes in a Symbol-font run are
//! Symbol characters, everything else is in the document encoding
//! (libmwaw `MWAWFontConverter`; `docs/format/styles.md`, Font encodings).

use crate::style::decode_symbol;
use crate::{Document, Encoding, FontEncoding, TextFrame};

/// `frame.text[from..to]`, decoded per character run.
#[must_use]
pub fn decode_runs(doc: &Document, frame: &TextFrame, from: usize, to: usize, encoding: Encoding) -> String {
    let Some(text) = frame.text.get(from..to) else {
        return String::new();
    };
    let symbol = |font_id: u16| doc.font_encoding_hint(font_id) == Some(FontEncoding::Symbol);
    if !frame.runs.iter().any(|run| symbol(run.font_id)) {
        return encoding.decode(text);
    }
    let mut out = String::new();
    let mut at = from;
    while at < to {
        let index = frame.runs.partition_point(|run| run.start as usize <= at);
        let in_symbol = index
            .checked_sub(1)
            .is_some_and(|i| symbol(frame.runs[i].font_id));
        let end = frame
            .runs
            .get(index)
            .map_or(to, |next| (next.start as usize).clamp(at + 1, to));
        let piece = &frame.text[at..end];
        if in_symbol {
            out.push_str(&decode_symbol(piece, |b| encoding.decode(b)));
        } else {
            out.push_str(&encoding.decode(piece));
        }
        at = end;
    }
    out
}
