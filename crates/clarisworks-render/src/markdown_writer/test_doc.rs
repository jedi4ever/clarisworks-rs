//! Synthetic documents for the writer's unit tests: a parsed header-only file with frames,
//! runs and tokens added in code.

use clarisworks::{
    parse, CharRun, Document, Face, FramePosition, Mark, MarkAnchor, MarkKind, TextFrame, Token, TokenKind,
};

/// An empty word-processing document of `generation_byte` (6 = AppleWorks 6).
pub fn empty_document(generation_byte: u8, kind_byte: u8) -> Document {
    let mut bytes = vec![0u8; 300];
    bytes[0] = generation_byte;
    bytes[4..8].copy_from_slice(b"BOBO");
    bytes[278] = kind_byte;
    parse(&bytes).expect("header-only file")
}

/// Word-processing kind byte.
pub const WORD_PROCESSING: u8 = 1;

/// A run starting at `start` with `face` bits and `size`.
pub fn run(start: u32, face: u16, size: u8) -> CharRun {
    CharRun {
        start,
        font_id: 0,
        face: Face(face),
        size,
        color: None,
        line_face: 0,
        style: None,
    }
}

/// A frame of `position` with `text`, `runs` and `tokens` (positions in bytes).
pub fn frame(
    zone_id: u16,
    position: FramePosition,
    text: &[u8],
    runs: Vec<CharRun>,
    tokens: Vec<(u32, TokenKind)>,
) -> TextFrame {
    TextFrame {
        offset: 0,
        zone_id,
        position,
        linkable: false,
        text: text.to_vec(),
        runs,
        tokens: tokens
            .into_iter()
            .map(|(position, kind)| Token {
                position,
                kind,
                offset: 0,
            })
            .collect(),
        paragraphs: Vec::new(),
        sections: Vec::new(),
        stored_columns: Vec::new(),
    }
}

/// A word-processing document whose body (zone 1) is `text` with `runs` and `tokens`.
pub fn body_document(text: &[u8], runs: Vec<CharRun>, tokens: Vec<(u32, TokenKind)>) -> Document {
    let mut doc = empty_document(5, WORD_PROCESSING);
    doc.text_frames
        .push(frame(1, FramePosition::Main, text, runs, tokens));
    doc
}

/// A mark with `id` and `name` on bytes `start..end` of the body (zone 1).
pub fn text_mark(id: u16, name: &[u8], kind: MarkKind, start: u32, end: u32) -> Mark {
    Mark {
        offset: 0,
        id,
        name: name.to_vec(),
        kind,
        anchor: MarkAnchor::Text {
            zone_id: 1,
            start,
            end,
        },
    }
}

/// A URL link mark on `start..end` of the body.
pub fn url_mark(id: u16, url: &str, start: u32, end: u32) -> Mark {
    let target = url.as_bytes().to_vec();
    text_mark(id, b"link", MarkKind::Url { target }, start, end)
}
