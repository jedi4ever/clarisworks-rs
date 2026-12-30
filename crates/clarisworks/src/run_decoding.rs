//! Decoding a frame's text run by run: bytes in a Symbol, Zapf Dingbats or Wingdings run
//! are that font's characters, everything else is in the document encoding
//! (libmwaw `MWAWFontConverter`; `docs/format/styles.md`, Font encodings).

use crate::style::{decode_font_text, has_own_charset};
use crate::{Document, Encoding, FontEncoding, TextFrame};

/// `frame.text[from..to]`, decoded per character run.
#[must_use]
pub fn decode_runs(doc: &Document, frame: &TextFrame, from: usize, to: usize, encoding: Encoding) -> String {
    let Some(text) = frame.text.get(from..to) else {
        return String::new();
    };
    let own = |font_id: u16| doc.font_encoding_hint(font_id).filter(|e| has_own_charset(*e));
    if !frame.runs.iter().any(|run| own(run.font_id).is_some()) {
        return encoding.decode(text);
    }
    let mut out = String::new();
    let mut at = from;
    while at < to {
        let index = frame.runs.partition_point(|run| run.start as usize <= at);
        let charset: Option<FontEncoding> = index.checked_sub(1).and_then(|i| own(frame.runs[i].font_id));
        let end = frame
            .runs
            .get(index)
            .map_or(to, |next| (next.start as usize).clamp(at + 1, to));
        let piece = &frame.text[at..end];
        match charset {
            Some(font) => out.push_str(&decode_font_text(font, piece, |b| encoding.decode(b))),
            None => out.push_str(&encoding.decode(piece)),
        }
        at = end;
    }
    out
}
