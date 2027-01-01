use super::*;
use crate::test_doc::{body_document, frame};
use clarisworks::{FramePosition, TokenKind};
use clarisworks_render::style::TextStyle;

#[test]
fn a_footnote_mark_becomes_a_reference_and_its_note_a_footnote() {
    let mut doc = body_document(b"See\x03 here", vec![(3, TokenKind::Footnote { zone_id: 5 })]);
    doc.text_frames
        .push(frame(5, FramePosition::Footnote, b"The note", Vec::new()));
    let fonts = clarisworks_render::internals::fonts::FontSet::bundled().unwrap();
    let model = flow_document(&doc, Encoding::MacRoman, &fonts);
    assert_eq!(model.footnotes.len(), 1);
    let note_text: String = model.footnotes[0][0]
        .runs
        .iter()
        .filter_map(|p| match p {
            Piece::Text(text, _) => Some(text.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(note_text.trim(), "The note");
    let Block::Paragraph(body) = &model.sections[0].blocks[0] else {
        panic!()
    };
    assert!(
        body.runs.iter().any(|p| matches!(p, Piece::NoteRef(1, _))),
        "{:?}",
        body.runs
    );
}

#[test]
fn the_renderer_s_note_mark_is_dropped() {
    let style = TextStyle::default();
    let para = |pieces: Vec<Piece>| Para {
        runs: pieces,
        ..Para::default()
    };
    let cleaned = without_mark(para(vec![Piece::Text("[12] Text".into(), style)]));
    assert!(matches!(&cleaned.runs[0], Piece::Text(t, _) if t == "Text"));
    let cleaned = without_mark(para(vec![
        Piece::Text("[1] ".into(), style),
        Piece::Text("x".into(), style),
    ]));
    assert_eq!(cleaned.runs.len(), 1);
    let cleaned = without_mark(para(vec![Piece::NoteRef(1, style)]));
    assert_eq!(cleaned.runs.len(), 0);
    let kept = without_mark(para(vec![Piece::Text("[a] b".into(), style)]));
    assert!(matches!(&kept.runs[0], Piece::Text(t, _) if t == "[a] b"));
    assert_eq!(without_mark(Para::default()).runs.len(), 0);
}
