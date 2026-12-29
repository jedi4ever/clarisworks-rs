//! Paragraphs whose ruler has a list label start with the label in the PDF (numbered per
//! level), and plain text keeps libmwaw's output (no labels).

#[path = "../../clarisworks/tests/support/mod.rs"]
mod support;

use clarisworks::{
    parse, Alignment, Document, Encoding, LineSpacing, ListLabel, ListStyle, ParagraphRun, Ruler,
};
use clarisworks_render::internals::build::frame_paragraphs;
use support::{document, text_frame, TextFrameSpec};

fn ruler(list: Option<ListLabel>) -> Ruler {
    Ruler {
        alignment: Alignment::Left,
        left_indent: 0.0,
        right_indent: 0.0,
        first_line_indent: 0.0,
        line_spacing: Some(LineSpacing::Proportional(1.0)),
        space_before: 0.0,
        space_after: 0.0,
        tabs: Vec::new(),
        list,
    }
}

/// "One\rTwo\rSub\rThree\rPlain\rAgain": rulers 0 numeric level 1, 1 lower alpha level 2,
/// 2 none, 3 bullet.
fn doc() -> Document {
    let chunk = b"One\rTwo\rSub\rThree\rPlain\rAgain\rDot\0".to_vec();
    let mut doc = parse(&document(5, &[text_frame(&TextFrameSpec::main(5, vec![&chunk]))])).unwrap();
    let label = |style, level| Some(ListLabel { style, level });
    doc.rulers = vec![
        ruler(label(ListStyle::Numeric, 1)),
        ruler(label(ListStyle::LowerAlpha, 2)),
        ruler(None),
        ruler(label(ListStyle::Bullet, 1)),
    ];
    let runs = [(0, 0), (4, 0), (8, 1), (12, 0), (18, 2), (24, 0), (30, 3)];
    doc.text_frames[0].paragraphs = runs
        .iter()
        .map(|&(start, ruler)| ParagraphRun {
            start,
            style_ref: 0,
            ruler_id: Some(ruler),
        })
        .collect();
    doc
}

#[test]
fn numbered_and_bulleted_paragraphs_get_their_labels() {
    let doc = doc();
    let texts: Vec<String> = frame_paragraphs(&doc, &doc.text_frames[0], Encoding::MacRoman)
        .iter()
        .map(|p| p.runs.iter().map(|r| r.text.as_str()).collect())
        .collect();
    assert_eq!(
        texts,
        [
            "1. One",
            "2. Two",
            "a. Sub",
            "3. Three",
            "Plain",
            "1. Again",
            "\u{2022} Dot"
        ]
    );
}

#[test]
fn plain_text_has_no_labels() {
    assert!(doc().plain_text(Encoding::MacRoman).starts_with("One\nTwo\nSub"));
}
