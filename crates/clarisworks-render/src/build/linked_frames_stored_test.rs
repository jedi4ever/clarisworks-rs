use super::*;
use crate::layout::break_paragraph;
use crate::layout::fake::HalfEm;
use crate::model::RenderItem;
use crate::style::{StoredBreak, StyledText, TextStyle};

fn paragraph(text: &str, columns: u16) -> Paragraph {
    Paragraph {
        runs: vec![StyledText::plain(
            text,
            TextStyle {
                size: 10.0,
                ..TextStyle::default()
            },
        )],
        stored: StoredBreak {
            columns,
            continues: false,
            saved_layout: true,
        },
        ..Paragraph::default()
    }
}

fn rect(height: f32) -> Rect {
    Rect {
        x: 0.0,
        y: 0.0,
        width: 100.0,
        height,
    }
}

/// (page, lines) of every text block.
fn blocks(items: &[PlacedItem]) -> Vec<(usize, usize)> {
    items
        .iter()
        .map(|p| match &p.item {
            RenderItem::TextBlock(b) => (p.page, b.lines.len()),
            _ => unreachable!(),
        })
        .collect()
}

#[test]
fn each_frame_starts_at_its_saved_column_start() {
    // Room for three lines per frame, but AppleWorks started frame 2 after one line.
    let paragraphs = [paragraph("a", 0), paragraph("b", 1), paragraph("c", 0)];
    let line = break_paragraph(&paragraphs[0], 100.0, &HalfEm)[0].height();
    let frames = [(0, rect(line * 3.0)), (1, rect(line * 3.0))];
    let items = flow_through_frames(&paragraphs, &frames, rect(line * 3.0), &HalfEm);
    assert_eq!(blocks(&items), [(0, 1), (1, 2)]);
}

#[test]
fn lines_stay_in_their_saved_frame_when_our_text_runs_taller() {
    let paragraphs = [paragraph("a", 0), paragraph("b", 0), paragraph("c", 1)];
    let line = break_paragraph(&paragraphs[0], 100.0, &HalfEm)[0].height();
    let frames = [(0, rect(line * 1.5)), (1, rect(line * 3.0))];
    let items = flow_through_frames(&paragraphs, &frames, rect(line * 3.0), &HalfEm);
    assert_eq!(blocks(&items), [(0, 2), (1, 1)]);
}

#[test]
fn a_frame_appleworks_left_empty_stays_empty() {
    let paragraphs = [paragraph("a", 0), paragraph("b", 2)];
    let line = break_paragraph(&paragraphs[0], 100.0, &HalfEm)[0].height();
    let frames = [
        (0, rect(line * 3.0)),
        (0, rect(line * 3.0)),
        (1, rect(line * 3.0)),
    ];
    let items = flow_through_frames(&paragraphs, &frames, rect(line * 3.0), &HalfEm);
    assert_eq!(blocks(&items), [(0, 1), (1, 1)]);
}

#[test]
fn a_one_column_saved_layout_keeps_its_text_in_the_frame() {
    let mut paragraphs = [paragraph("a", 0), paragraph("b", 0)];
    let line = break_paragraph(&paragraphs[0], 100.0, &HalfEm)[0].height();
    let frames = [(0, rect(line * 1.5))];
    let items = flow_through_frames(&paragraphs, &frames, rect(line * 3.0), &HalfEm);
    assert_eq!(blocks(&items), [(0, 2)]);
    // Without a saved layout the second line moves on to a new page.
    for p in &mut paragraphs {
        p.stored.saved_layout = false;
    }
    let items = flow_through_frames(&paragraphs, &frames, rect(line * 3.0), &HalfEm);
    assert_eq!(blocks(&items), [(0, 1), (1, 1)]);
}

#[test]
fn saved_starts_that_do_not_match_the_frames_are_ignored() {
    // Two saved starts for two frames: the frames hold whole lines as usual.
    let paragraphs = [paragraph("a", 0), paragraph("b", 1), paragraph("c", 1)];
    let line = break_paragraph(&paragraphs[0], 100.0, &HalfEm)[0].height();
    let frames = [(0, rect(line * 3.0)), (1, rect(line * 3.0))];
    let items = flow_through_frames(&paragraphs, &frames, rect(line * 3.0), &HalfEm);
    assert_eq!(blocks(&items), [(0, 3)]);
}
