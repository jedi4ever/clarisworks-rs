//! The line-by-line fill of linked frames (`line_flow`) next to wrap objects that leave a
//! frame no room beside them, and with footnotes on the frame's page.

use super::*;
use crate::layout::fake::HalfEm;
use crate::model::RenderItem;
use crate::run_field::RunField;
use crate::style::{StyledText, TextStyle};

fn paragraph(text: &str) -> Paragraph {
    let style = TextStyle {
        size: 10.0,
        ..TextStyle::default()
    };
    Paragraph {
        runs: vec![StyledText::plain(text, style)],
        ..Paragraph::default()
    }
}

/// A paragraph ending in the mark of note `number`.
fn marked(text: &str, number: usize) -> Paragraph {
    let mut paragraph = paragraph(text);
    paragraph.runs.push(StyledText {
        field: Some(RunField::NoteAnchor { number }),
        ..StyledText::plain("1", paragraph.runs[0].style)
    });
    paragraph
}

fn rect(height: f32) -> Rect {
    Rect {
        x: 0.0,
        y: 0.0,
        width: 100.0,
        height,
    }
}

/// (page, baselines) of every text block.
fn blocks(items: &[PlacedItem]) -> Vec<(usize, Vec<f32>)> {
    items
        .iter()
        .map(|p| match &p.item {
            RenderItem::TextBlock(b) => (p.page, b.lines.iter().map(|l| l.baseline).collect()),
            _ => unreachable!(),
        })
        .collect()
}

fn flow(paragraphs: &[Paragraph], obstacles: &[(usize, Rect)]) -> Vec<(usize, Vec<f32>)> {
    let frames = [(0, rect(100.0))];
    let items = flow_through_frames_with_notes(paragraphs, &frames, rect(100.0), &HalfEm, None, obstacles);
    blocks(&items)
}

#[test]
fn a_line_with_no_room_beside_a_wrap_object_goes_below_it() {
    let banner = Rect {
        width: 200.0,
        ..rect(30.0)
    };
    // Top 30, baseline 8 below it; the next line follows.
    assert_eq!(
        flow(&[paragraph("a"), paragraph("b")], &[(0, banner)]),
        [(0, vec![38.0, 48.0])]
    );
}

#[test]
fn a_frame_covered_to_its_bottom_takes_its_lines_as_if_free() {
    // Nothing beside the object and nothing below it in the frame: the text is not lost.
    let cover = Rect {
        width: 200.0,
        ..rect(300.0)
    };
    assert_eq!(flow(&[paragraph("a")], &[(0, cover)]), [(0, vec![8.0])]);
}

#[test]
fn a_frames_text_stops_above_the_notes_of_its_page() {
    // Room for three lines, but the note of "a" (9-point rule and a 10-point line) takes the
    // bottom of page 0: "b" and "c" continue on the next page, which has no notes.
    let frames = [(0, rect(30.0))];
    let mut notes = PageNotes::new(vec![(1, vec![paragraph("note")])], rect(30.0), &HalfEm);
    let paragraphs = [marked("a", 1), paragraph("b"), paragraph("c")];
    let items =
        flow_through_frames_with_notes(&paragraphs, &frames, rect(30.0), &HalfEm, Some(&mut notes), &[]);
    assert_eq!(blocks(&items), [(0, vec![8.0]), (1, vec![8.0, 18.0])]);
    assert_eq!(notes.pages(), [0]);
    let without = flow_through_frames(&paragraphs, &frames, rect(30.0), &HalfEm);
    assert_eq!(blocks(&without), [(0, vec![8.0, 18.0, 28.0])]);
}
