//! The Markdown writer on synthetic files, checked through a CommonMark + GFM parser.

#[path = "../../clarisworks/tests/support/mod.rs"]
mod support;

mod markdown_events;

use clarisworks::{parse, Encoding, Token, TokenKind};
use clarisworks_render::markdown_writer::{
    render_markdown, render_markdown_with, FrontMatter, MarkdownOptions,
};
use markdown_events::{outline, visible_text};
use support::table::{extended, pascal, sheet_cell_v5, spreadsheet_document, stored};
use support::table_db::{database_document, db_number, db_text};
use support::{document, text_frame, Run, TextFrameSpec};

fn frame(zone_id: u16, text_type: u8, text: &[u8], runs: Vec<Run>) -> Vec<u8> {
    let mut chunk = text.to_vec();
    chunk.push(0);
    text_frame(&TextFrameSpec {
        zone_id,
        text_type,
        runs,
        ..TextFrameSpec::main(6, vec![&chunk])
    })
}

fn run(start: u32, face: u16, size: u8) -> Run {
    Run {
        start,
        font: 0,
        face,
        size,
    }
}

const BODY: &[u8] = b"A Title\rSome *body* text with a note\x02.\rMore body text here.\r\
\xa5\tFirst point\r\xa5\tSecond point\rThe end of it.";

/// A letter: a bold 18 pt title, body text with a footnote, a bullet list; a header.
fn letter() -> clarisworks::Document {
    let runs = vec![run(0, 1, 18), run(7, 0, 12), run(13, 2, 12), run(19, 0, 12)];
    let mut doc = parse(&document(
        6,
        &[
            frame(1, 0, BODY, runs),
            frame(7, 0x60, b"The note text.", vec![]),
            frame(8, 0x20, b"Letterhead", vec![]),
        ],
    ))
    .unwrap();
    let position = u32::try_from(BODY.iter().position(|&b| b == 2).unwrap()).unwrap();
    doc.text_frames[0].tokens = vec![Token {
        position,
        kind: TokenKind::Footnote { zone_id: 7 },
        offset: 0,
    }];
    doc
}

#[test]
fn writes_a_letter_with_heading_styles_list_and_footnote() {
    let markdown = render_markdown(&letter(), Encoding::MacRoman);
    assert_eq!(
        markdown,
        "# A Title\n\nSome *\\*body\\** text with a note[^1].\n\nMore body text here.\n\n\
- First point\n- Second point\n\nThe end of it.\n\n[^1]: The note text.\n"
    );
    assert_eq!(
        outline(&markdown),
        ["h1", "p", "em", "ref 1", "p", "ul", "li", "li", "/list", "p", "note 1", "p"]
    );
    assert!(visible_text(&markdown).contains("Some *body* text"));
}

#[test]
fn options_switch_guessing_headers_and_front_matter() {
    let options = MarkdownOptions {
        guess_headings: false,
        headers: true,
        front_matter: Some(FrontMatter {
            title: "letter".into(),
            source: Some("letter.cwk".into()),
        }),
        ..MarkdownOptions::default()
    };
    let markdown = render_markdown_with(&letter(), Encoding::MacRoman, &options).text;
    assert!(
        markdown.starts_with("---\ntitle: \"letter\"\nkind: word-processing\ngeneration: AppleWorks 6\n"),
        "{markdown}"
    );
    assert!(
        markdown.contains("---\n\nLetterhead\n\n**A Title**\n\n"),
        "{markdown}"
    );
}

#[test]
fn writes_a_spreadsheet_as_a_table_headed_by_column_letters() {
    let mut cells = vec![stored(0, 0, sheet_cell_v5(3, &pascal(b"Item|1")))];
    cells.push(stored(1, 1, sheet_cell_v5(2, &extended(42))));
    let doc = parse(&spreadsheet_document(5, &cells)).unwrap();
    let markdown = render_markdown(&doc, Encoding::MacRoman);
    assert_eq!(markdown, "| A | B |\n| --- | ---: |\n| Item\\|1 | |\n| | 42 |\n");
    assert_eq!(outline(&markdown).iter().filter(|e| *e == "td").count(), 6);
}

#[test]
fn writes_a_database_with_its_field_names_as_header() {
    let fields: &[(&[u8], u8)] = &[(b"Name", 0), (b"Age", 1)];
    let cells = vec![stored(0, 0, db_text(5, b"Ann")), stored(1, 0, db_number(5, 41))];
    let doc = parse(&database_document(5, fields, &cells)).unwrap();
    let markdown = render_markdown(&doc, Encoding::MacRoman);
    assert!(markdown.starts_with("| Name | Age |\n| --- | "), "{markdown}");
    assert!(markdown.contains("| Ann | 41 |"), "{markdown}");
}

#[test]
fn never_panics_on_a_truncated_file() {
    let bytes = document(
        6,
        &[
            frame(1, 0, BODY, vec![run(0, 1, 18)]),
            frame(7, 0x60, b"Note", vec![]),
        ],
    );
    for len in 0..bytes.len() {
        if let Ok(doc) = parse(&bytes[..len]) {
            let _ = render_markdown(&doc, Encoding::MacRoman);
        }
    }
}
