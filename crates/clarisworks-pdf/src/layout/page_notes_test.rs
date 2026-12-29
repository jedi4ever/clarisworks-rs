use super::*;
use crate::layout::fake::HalfEm;
use crate::style::{StyledText, TextStyle};

fn note(text: &str) -> Vec<Paragraph> {
    let style = TextStyle {
        size: 10.0,
        ..TextStyle::default()
    };
    vec![Paragraph {
        runs: vec![StyledText::plain(text, style)],
        ..Paragraph::default()
    }]
}

fn area() -> Rect {
    Rect {
        x: 72.0,
        y: 72.0,
        width: 100.0,
        height: 100.0,
    }
}

#[test]
fn a_note_sits_at_the_bottom_of_its_page_under_a_rule() {
    let mut notes = PageNotes::new(vec![(1, note("[1] one")), (2, note("[2] two"))], area(), &HalfEm);
    assert!((notes.extra(0, &[1]) - (SEPARATOR_SPACE + 10.0)).abs() < 0.001);
    notes.add(0, &[1], 50.0);
    assert!((notes.height(0) - (SEPARATOR_SPACE + 10.0)).abs() < 0.001);
    assert!(notes.extra(0, &[1]).abs() < 0.001, "placed once");
    assert!((notes.extra(0, &[2]) - 10.0).abs() < 0.001, "one rule per page");
    let items = notes.items(area());
    assert_eq!(items.len(), 2);
    let (page, RenderItem::TextBlock(block)) = &items[1] else {
        panic!("the notes' text");
    };
    assert_eq!(*page, 0);
    // Bottom 172: the line's top at 162, baseline 170.
    assert!((block.lines[0].baseline - 170.0).abs() < 0.001);
    assert!(matches!(items[0].1, RenderItem::Shape(_)));
}

#[test]
fn a_long_note_continues_on_the_next_page() {
    let long = "aaaa bbbb cccc dddd eeee ffff gggg hhhh";
    let narrow = Rect {
        width: 50.0,
        ..area()
    };
    let mut notes = PageNotes::new(vec![(1, note(long))], narrow, &HalfEm);
    // 50 pt wide, 5 pt per character: two words per line, four lines.
    notes.add(3, &[1], SEPARATOR_SPACE + 25.0);
    assert!((notes.height(3) - (SEPARATOR_SPACE + 20.0)).abs() < 0.001);
    assert!((notes.height(4) - (SEPARATOR_SPACE + 20.0)).abs() < 0.001);
    assert_eq!(notes.pages(), [3, 4]);
}

#[test]
fn marks_are_read_from_the_line_fields() {
    let mut paragraph = note("x");
    paragraph[0].runs.push(StyledText {
        field: Some(RunField::NoteAnchor { number: 4 }),
        ..StyledText::plain("[4]", TextStyle::default())
    });
    let lines = break_paragraph(&paragraph[0], 100.0, &HalfEm);
    assert_eq!(note_marks(&lines[0]), [4]);
}
