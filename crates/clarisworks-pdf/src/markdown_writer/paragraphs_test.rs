use super::*;
use crate::markdown_writer::test_doc::{body_document, run};
use clarisworks::TokenKind;

#[test]
fn splits_paragraphs_and_keeps_line_breaks_inside() {
    let doc = body_document(b"One\ntwo\rThree\x0bFour\r", vec![], vec![]);
    let paragraphs = frame_paragraphs(&doc, &doc.text_frames[0], Encoding::MacRoman);
    let texts: Vec<String> = paragraphs.iter().map(MdParagraph::plain).collect();
    assert_eq!(texts, ["One\ntwo", "Three", "Four"]);
    assert_eq!(paragraphs[0].inlines[1], Inline::LineBreak);
}

#[test]
fn styles_text_from_the_character_runs() {
    let doc = body_document(b"plain bold", vec![run(0, 0, 12), run(6, 1, 18)], vec![]);
    let paragraphs = frame_paragraphs(&doc, &doc.text_frames[0], Encoding::MacRoman);
    let Inline::Text { text, face, size } = &paragraphs[0].inlines[1] else {
        panic!("{:?}", paragraphs[0].inlines);
    };
    assert_eq!((text.as_str(), face.bold, *size), ("bold", true, 18.0));
}

#[test]
fn turns_tokens_into_notes_and_fields_and_drops_the_rest() {
    let tokens = vec![
        (1, TokenKind::Footnote { zone_id: 4 }),
        (
            3,
            TokenKind::Field {
                name: b"Name".to_vec(),
            },
        ),
        (5, TokenKind::PageNumber),
    ];
    let doc = body_document(b"a\x02b\x05c\x06d\x0ee", vec![], tokens);
    let paragraphs = frame_paragraphs(&doc, &doc.text_frames[0], Encoding::MacRoman);
    assert_eq!(paragraphs[0].inlines[1], Inline::NoteRef(4));
    assert_eq!(paragraphs[0].plain(), "ab\u{ab}Name\u{bb}cde");
}

#[test]
fn never_panics_on_truncated_frames() {
    let full = b"a\x02b\rc\nd";
    for len in 0..=full.len() {
        let tokens = vec![
            (1, TokenKind::Footnote { zone_id: 4 }),
            (40, TokenKind::PageCount),
        ];
        let doc = body_document(&full[..len], vec![run(0, 1, 9), run(30, 2, 0)], tokens);
        let _ = frame_paragraphs(&doc, &doc.text_frames[0], Encoding::ShiftJis);
    }
}
