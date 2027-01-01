use super::*;
use crate::docx::model::{AnchorKind, Anchored, Piece as Run, Table, TextBoxSpec};
use clarisworks_render::internals::fonts::FontSet;
use clarisworks_render::style::{StyledText, TextStyle};

fn paragraph(text: &str, continues: bool) -> Paragraph {
    let mut paragraph = Paragraph {
        runs: vec![StyledText::plain(text, TextStyle::default())],
        ..Paragraph::default()
    };
    paragraph.stored.continues = continues;
    paragraph
}

fn text_box() -> Placed {
    Placed::Object(Anchored {
        rect: Rect::default(),
        behind: false,
        kind: AnchorKind::TextBox(TextBoxSpec::default()),
    })
}

fn content() -> Rect {
    Rect {
        x: 72.0,
        y: 72.0,
        width: 468.0,
        height: 648.0,
    }
}

#[test]
fn objects_on_pages_past_the_text_get_empty_paragraphs_after_page_breaks() {
    let fonts = FontSet::bundled().unwrap();
    let mut pieces = vec![Piece::new(paragraph("One", false))];
    let mut by_page = HashMap::from([
        (0, vec![text_box()]),
        (2, vec![text_box(), Placed::Table(Table::default())]),
    ]);
    anchor_pages(&mut pieces, &mut by_page, &fonts, content());
    assert_eq!(pieces.len(), 3);
    assert!(pieces[2].paragraph.page_break_before && pieces[2].page == 2);
    assert_eq!(
        (
            pieces[0].anchors.len(),
            pieces[1].anchors.len(),
            pieces[2].anchors.len()
        ),
        (1, 0, 2)
    );
    let converter = RunConverter {
        measure: &fonts,
        notes: HashMap::new(),
    };
    let merged = merge_pieces(pieces, &converter);
    assert_eq!(merged[2].1.anchored.len(), 1);
    assert_eq!(
        merged[2].2.len(),
        1,
        "the floating table goes before the paragraph"
    );
}

#[test]
fn continued_pieces_join_unless_they_carry_objects() {
    let fonts = FontSet::bundled().unwrap();
    let converter = RunConverter {
        measure: &fonts,
        notes: HashMap::new(),
    };
    let pieces = vec![
        Piece::new(paragraph("Start ", true)),
        Piece::new(paragraph("end", true)),
        Piece {
            anchors: vec![text_box()],
            ..Piece::new(paragraph("kept", false))
        },
    ];
    let merged = merge_pieces(pieces, &converter);
    assert_eq!(merged.len(), 2);
    let texts: Vec<&str> = merged[0]
        .1
        .runs
        .iter()
        .filter_map(|r| match r {
            Run::Text(text, _) => Some(text.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(texts, ["Start ", "end"]);
    let mut empty = Vec::new();
    anchor_pages(
        &mut empty,
        &mut HashMap::from([(0, vec![text_box()])]),
        &fonts,
        content(),
    );
    assert_eq!(empty.len(), 1, "an empty body gets one paragraph to anchor to");
}
