use super::*;
use crate::layout::break_paragraph;
use crate::layout::fake::HalfEm;
use crate::model::RenderItem;
use crate::style::{StyledText, TextStyle};

fn paragraph(text: &str) -> Paragraph {
    Paragraph {
        runs: vec![StyledText::plain(
            text,
            TextStyle {
                size: 10.0,
                ..TextStyle::default()
            },
        )],
        ..Paragraph::default()
    }
}

fn rect(x: f32, height: f32) -> Rect {
    Rect {
        x,
        y: 0.0,
        width: 100.0,
        height,
    }
}

#[test]
fn fills_frames_in_order_then_new_pages() {
    let paragraphs: Vec<Paragraph> = (0..5).map(|i| paragraph(&format!("p{i}"))).collect();
    let line = break_paragraph(&paragraphs[0], 100.0, &HalfEm)[0].height();
    let frames = [(0, rect(0.0, line * 2.0)), (0, rect(200.0, line))];
    let items = flow_through_frames(&paragraphs, &frames, rect(0.0, line), &HalfEm);
    let placed: Vec<(usize, usize, f32)> = items
        .iter()
        .map(|p| match &p.item {
            RenderItem::TextBlock(b) => (p.page, b.lines.len(), b.rect.x),
            _ => unreachable!(),
        })
        .collect();
    assert_eq!(placed, [(0, 2, 0.0), (0, 1, 200.0), (1, 1, 0.0), (2, 1, 0.0)]);
}

#[test]
fn a_paragraph_taller_than_its_frame_continues_in_the_next() {
    let words = "aaaaaaaaaaaaaaaaaaa ".repeat(3);
    let paragraphs = [paragraph(words.trim_end())];
    let line = break_paragraph(&paragraphs[0], 100.0, &HalfEm)[0].height();
    let frames = [(0, rect(0.0, line * 1.5)), (1, rect(0.0, line * 2.0))];
    let items = flow_through_frames(&paragraphs, &frames, rect(0.0, line), &HalfEm);
    let placed: Vec<(usize, usize)> = items
        .iter()
        .map(|p| match &p.item {
            RenderItem::TextBlock(b) => (p.page, b.lines.len()),
            _ => unreachable!(),
        })
        .collect();
    assert_eq!(placed, [(0, 1), (1, 2)]);
}

#[test]
fn text_still_flows_on_when_frames_outnumber_its_column_breaks() {
    let line = break_paragraph(&paragraph("a"), 100.0, &HalfEm)[0].height();
    let mut third = paragraph("b");
    third.column_break_before = true;
    let paragraphs = [paragraph("t"), paragraph("u"), third, paragraph("c")];
    let frames = [
        (0, rect(0.0, line)),
        (0, rect(100.0, line)),
        (0, rect(200.0, line)),
        (0, rect(300.0, line)),
    ];
    let items = flow_through_frames(&paragraphs, &frames, rect(0.0, line), &HalfEm);
    let xs: Vec<f32> = items
        .iter()
        .map(|p| match &p.item {
            RenderItem::TextBlock(b) => b.rect.x,
            _ => unreachable!(),
        })
        .collect();
    assert_eq!(xs, [0.0, 100.0, 200.0, 300.0]);
}

#[test]
fn a_frame_keeps_its_overflow_when_a_column_break_follows() {
    let line = break_paragraph(&paragraph("a"), 100.0, &HalfEm)[0].height();
    let mut third = paragraph("c");
    third.column_break_before = true;
    let paragraphs = [paragraph("a"), paragraph("b"), third];
    let frames = [(0, rect(0.0, line)), (0, rect(200.0, line))];
    let items = flow_through_frames(&paragraphs, &frames, rect(0.0, line), &HalfEm);
    let placed: Vec<(f32, usize)> = items
        .iter()
        .map(|p| match &p.item {
            RenderItem::TextBlock(b) => (b.rect.x, b.lines.len()),
            _ => unreachable!(),
        })
        .collect();
    assert_eq!(placed, [(0.0, 2), (200.0, 1)]);
}

#[test]
fn a_column_break_inside_a_chain_starts_the_next_frame() {
    let mut second = paragraph("b");
    second.column_break_before = true;
    let paragraphs = [paragraph("a"), second];
    let frames = [(0, rect(0.0, 500.0)), (0, rect(200.0, 500.0))];
    let items = flow_through_frames(&paragraphs, &frames, rect(0.0, 500.0), &HalfEm);
    let xs: Vec<f32> = items
        .iter()
        .map(|p| match &p.item {
            RenderItem::TextBlock(b) => b.rect.x,
            _ => unreachable!(),
        })
        .collect();
    assert_eq!(xs, [0.0, 200.0]);
}

#[test]
fn a_column_break_starts_the_next_frame() {
    let mut second = paragraph("b");
    second.page_break_before = true;
    let paragraphs = [paragraph("a"), second];
    let frames = [(0, rect(0.0, 500.0)), (0, rect(200.0, 500.0))];
    let items = flow_through_frames(&paragraphs, &frames, rect(0.0, 500.0), &HalfEm);
    assert_eq!(items.len(), 2);
}

#[test]
fn a_body_in_frames_wraps_around_the_wrap_objects_of_its_page() {
    // Public "Press Release": AppleWorks runs the body beside a spreadsheet frame with wrap
    // set, left and right of it on one baseline; only page 0 holds the object.
    let paragraphs = [paragraph("aaaa bbbb cccc dddd")];
    let line = break_paragraph(&paragraphs[0], 100.0, &HalfEm)[0].height();
    let keep_out = Rect {
        x: 50.0,
        y: 0.0,
        width: 5.0,
        height: line,
    };
    let frames = [(0, rect(0.0, line * 3.0))];
    let items = flow_through_frames_with_notes(
        &paragraphs,
        &frames,
        rect(0.0, line),
        &HalfEm,
        None,
        &[(0, keep_out)],
    );
    let RenderItem::TextBlock(block) = &items[0].item else {
        unreachable!()
    };
    let first: Vec<(f32, &str)> = block.lines[0]
        .segments
        .iter()
        .map(|s| (s.x, s.text.as_str()))
        .collect();
    assert_eq!(first, [(0.0, "aaaa bbbb "), (55.0, "cccc dddd")]);
    let elsewhere = flow_through_frames_with_notes(
        &paragraphs,
        &frames,
        rect(0.0, line),
        &HalfEm,
        None,
        &[(1, keep_out)],
    );
    let RenderItem::TextBlock(block) = &elsewhere[0].item else {
        unreachable!()
    };
    assert_eq!(
        block.lines[0].segments.len(),
        1,
        "an object on another page does not matter"
    );
}
