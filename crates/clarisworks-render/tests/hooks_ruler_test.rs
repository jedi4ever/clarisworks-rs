//! The ruler hook: paragraph formats from `TextFrame.paragraphs` and `Document.rulers`.

#[path = "../../clarisworks/tests/support/mod.rs"]
mod support;

use clarisworks::{parse, Alignment as CwAlignment, Document, Encoding, LineSpacing, ParagraphRun, Ruler};
use clarisworks_render::internals::build::frame_paragraphs;
use clarisworks_render::internals::build::hooks::paragraph_format;
use clarisworks_render::style::{Alignment, ParagraphFormat, TabAlignment};
use support::{document, text_frame, TextFrameSpec};

fn ruler(alignment: CwAlignment) -> Ruler {
    Ruler {
        alignment,
        left_indent: 0.0,
        right_indent: 0.0,
        first_line_indent: 0.0,
        line_spacing: Some(LineSpacing::Proportional(1.0)),
        space_before: 0.0,
        space_after: 0.0,
        tabs: Vec::new(),
        list: None,
    }
}

fn para_run(start: u32, ruler_id: Option<u16>) -> ParagraphRun {
    ParagraphRun {
        start,
        style_ref: 0,
        ruler_id,
    }
}

/// "Title\rBody text\rEnd" with rulers 0 (centre), 1 (indented, spaced, tabs), 2 (right).
fn doc() -> Document {
    let chunk = b"Title\rBody text\rEnd\0".to_vec();
    let mut doc = parse(&document(6, &[text_frame(&TextFrameSpec::main(6, vec![&chunk]))])).unwrap();
    let mut body = ruler(CwAlignment::Justify);
    body.left_indent = 36.0;
    body.right_indent = 18.0;
    body.first_line_indent = -12.0;
    body.space_before = 6.0;
    body.space_after = 4.0;
    body.line_spacing = Some(LineSpacing::Points(20.0));
    body.tabs = vec![clarisworks::TabStop {
        position: 200.0,
        alignment: clarisworks::TabAlignment::Decimal,
        leader: None,
        decimal_char: b',',
    }];
    let mut end = ruler(CwAlignment::Right);
    end.line_spacing = Some(LineSpacing::Proportional(2.0));
    doc.rulers = vec![ruler(CwAlignment::Center), body, end];
    doc.text_frames[0].paragraphs = vec![para_run(0, Some(0)), para_run(6, Some(1)), para_run(16, Some(2))];
    doc
}

#[test]
fn each_paragraph_takes_the_ruler_of_its_run() {
    let doc = doc();
    let frame = &doc.text_frames[0];
    assert_eq!(paragraph_format(&doc, frame, 0).alignment, Alignment::Center);
    let body = paragraph_format(&doc, frame, 6);
    assert_eq!(body.alignment, Alignment::Justify);
    assert_eq!(
        (body.left_indent, body.right_indent, body.first_line_indent),
        (36.0, 18.0, -12.0)
    );
    assert_eq!((body.space_before, body.space_after), (6.0, 4.0));
    assert_eq!(body.line_height, Some(20.0));
    assert_eq!(body.tabs.len(), 1);
    assert_eq!(body.tabs[0].position, 200.0);
    assert_eq!(body.tabs[0].alignment, TabAlignment::Decimal);
    assert_eq!(body.tabs[0].decimal, ',');
    let end = paragraph_format(&doc, frame, 16);
    assert_eq!(
        (end.alignment, end.line_spacing, end.line_height),
        (Alignment::Right, 2.0, None)
    );
    let paragraphs = frame_paragraphs(&doc, frame, Encoding::MacRoman);
    assert_eq!(paragraphs[0].format.alignment, Alignment::Center);
    assert_eq!(paragraphs[2].format.alignment, Alignment::Right);
}

#[test]
fn no_runs_or_unresolved_rulers_give_the_default() {
    let mut doc = doc();
    doc.text_frames[0].paragraphs = vec![para_run(0, None)];
    let frame = &doc.text_frames[0];
    assert_eq!(paragraph_format(&doc, frame, 6), ParagraphFormat::default());
    doc.text_frames[0].paragraphs = vec![para_run(0, Some(99))];
    assert_eq!(
        paragraph_format(&doc, &doc.text_frames[0], 6),
        ParagraphFormat::default()
    );
    doc.text_frames[0].paragraphs.clear();
    assert_eq!(
        paragraph_format(&doc, &doc.text_frames[0], 0),
        ParagraphFormat::default()
    );
}

#[test]
fn absurd_values_are_clamped() {
    let mut doc = doc();
    doc.rulers[1].left_indent = 30_000.0;
    doc.rulers[1].line_spacing = Some(LineSpacing::Points(0.0));
    let body = paragraph_format(&doc, &doc.text_frames[0], 6);
    assert!(body.left_indent <= 1_000.0, "{}", body.left_indent);
    assert_eq!(body.line_height, None, "zero-point spacing means natural height");
}
