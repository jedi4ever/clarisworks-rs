use super::*;
use crate::markdown_writer::inline::NoteNumbers;
use crate::style::ParagraphFormat;

fn paragraph(text: &str, bold: bool, size: f32, indent: f32) -> MdParagraph {
    MdParagraph {
        inlines: vec![Inline::Text {
            text: text.into(),
            face: Face {
                bold,
                ..Face::default()
            },
            size,
        }],
        format: ParagraphFormat {
            left_indent: indent,
            ..ParagraphFormat::default()
        },
        style_name: None,
        list: None,
    }
}

fn render(paragraphs: &[MdParagraph], guessing: bool) -> String {
    let refs: Vec<&MdParagraph> = paragraphs.iter().collect();
    let guess = HeadingGuess::new(&refs);
    let mut notes = NoteNumbers::default();
    let mut picture = |_: usize| None;
    let mut context = InlineContext {
        html_underline: false,
        note_zones: &[],
        notes: &mut notes,
        picture: &mut picture,
        links: None,
    };
    render_paragraphs(paragraphs, guessing.then_some(&guess), &mut context).join("\n\n")
}

fn body(text: &str) -> MdParagraph {
    paragraph(text, false, 12.0, 0.0)
}

#[test]
fn separates_paragraphs_by_blank_lines_and_skips_empty_ones() {
    let paragraphs = [body("One."), body("  "), body(""), body("Two.")];
    assert_eq!(render(&paragraphs, true), "One.\n\nTwo.");
}

#[test]
fn writes_named_style_headings_with_their_level() {
    let mut title = body("Results #1");
    title.style_name = Some("Heading 2".into());
    assert_eq!(render(&[title, body("Text.")], false), "## Results \\#1\n\nText.");
}

#[test]
fn writes_guessed_headings_only_when_guessing() {
    let paragraphs = [
        paragraph("Chapter", true, 20.0, 0.0),
        body("Body text one."),
        body("Body text two."),
        body("Body text three."),
    ];
    assert!(render(&paragraphs, true).starts_with("# Chapter\n\n"));
    assert!(render(&paragraphs, false).starts_with("**Chapter**\n\n"));
}

#[test]
fn writes_list_runs_as_one_block_with_nesting() {
    let paragraphs = [
        body("Shopping:"),
        paragraph("•\tFruit", false, 12.0, 18.0),
        paragraph("-\tApples", false, 12.0, 36.0),
        paragraph("•\tBread", false, 12.0, 18.0),
        body("Then:"),
        paragraph("10. Pay", false, 12.0, 0.0),
        paragraph("11. Leave", false, 12.0, 0.0),
    ];
    assert_eq!(
        render(&paragraphs, true),
        "Shopping:\n\n- Fruit\n  - Apples\n- Bread\n\nThen:\n\n10. Pay\n11. Leave"
    );
}

#[test]
fn indents_continuation_lines_of_list_items() {
    let mut item = paragraph("1. First", false, 12.0, 0.0);
    item.inlines.push(Inline::LineBreak);
    item.inlines.push(Inline::Text {
        text: "more".into(),
        face: Face::default(),
        size: 12.0,
    });
    assert_eq!(render(&[item], false), "1. First\\\n   more");
}
