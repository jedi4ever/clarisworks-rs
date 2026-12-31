use super::{fit_line, free_stretches, OUTLINE_SLICE};
use crate::layout::fake::HalfEm;
use crate::layout::{BrokenLine, LineBreaker};
use crate::model::Rect;
use crate::style::{Paragraph, StyledText, TextStyle};

fn rect(x: f32, y: f32, width: f32, height: f32) -> Rect {
    Rect { x, y, width, height }
}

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

fn texts(line: &BrokenLine) -> Vec<(f32, String)> {
    line.segments.iter().map(|s| (s.x, s.text.clone())).collect()
}

#[test]
fn a_line_beside_a_box_keeps_the_stretches_left_and_right_of_it() {
    let box_ = [rect(100.0, 50.0, 40.0, 40.0)];
    // Above and below the box the line is free.
    assert_eq!(free_stretches(&box_, 30.0, 10.0, 0.0, 300.0), None);
    assert_eq!(free_stretches(&box_, 90.0, 10.0, 0.0, 300.0), None);
    assert_eq!(
        free_stretches(&box_, 60.0, 10.0, 0.0, 300.0),
        Some(vec![(0.0, 100.0), (140.0, 300.0)])
    );
    // A box outside the block does not matter; one across it leaves nothing.
    assert_eq!(free_stretches(&box_, 60.0, 10.0, 200.0, 300.0), None);
    let banner = [rect(0.0, 50.0, 300.0, 20.0)];
    assert_eq!(free_stretches(&banner, 55.0, 10.0, 10.0, 290.0), Some(vec![]));
}

#[test]
fn words_fill_the_stretch_left_of_the_box_then_the_one_right_of_it() {
    // 5 pt per character: "aaaa " is 25 pt. Left of the box 50 pt (two words), right of it
    // 45 pt ("cccc dddd" needs 45 without its space).
    let text = paragraph("aaaa bbbb cccc dddd eeee");
    let breaker = LineBreaker::new(&text, &HalfEm);
    let box_ = [rect(50.0, 0.0, 5.0, 30.0)];
    let (line, next) = fit_line(&breaker, &box_, 0.0, 0.0, 100.0).unwrap();
    assert_eq!(
        texts(&line),
        [(0.0, "aaaa bbbb ".to_string()), (55.0, "cccc dddd ".to_string())]
    );
    assert_eq!(next, 20);
    let (line, _) = fit_line(&breaker, &[], 0.0, 0.0, 100.0).unwrap();
    assert_eq!(texts(&line), [(0.0, "aaaa bbbb cccc dddd ".to_string())]);
}

#[test]
fn a_stretch_too_narrow_for_a_word_stays_empty_and_the_first_indent_bounds_the_line() {
    // Public "Press Release": the first line's indent leaves 10 pt left of the frame, so its
    // first words go right of it, without an indent there.
    let mut text = paragraph("aaaa bbbb");
    text.format.first_line_indent = 30.0;
    let breaker = LineBreaker::new(&text, &HalfEm);
    let box_ = [rect(40.0, 0.0, 20.0, 30.0)];
    let (line, _) = fit_line(&breaker, &box_, 0.0, 0.0, 85.0).unwrap();
    assert_eq!(texts(&line), [(60.0, "aaaa ".to_string())]);
}

#[test]
fn a_line_no_stretch_beside_an_outline_takes_moves_down_one_line() {
    // Synthetic `irr_30_oval_narrow_both`: AppleWorks skips the lines whose stretches beside
    // an irregular wrap are too narrow for the next word and goes on on the line grid.
    let text = paragraph("aaaa");
    let breaker = LineBreaker::new(&text, &HalfEm);
    let slices: Vec<Rect> = (0..80u8)
        .map(|i| rect(-10.0, 5.0 + OUTLINE_SLICE * f32::from(i), 200.0, OUTLINE_SLICE))
        .collect();
    assert_eq!(fit_line(&breaker, &slices, 0.0, 0.0, 100.0), Err(10.0));
}

#[test]
fn a_line_no_stretch_takes_goes_below_the_box_and_an_empty_line_stays() {
    let text = paragraph("aaaa");
    let breaker = LineBreaker::new(&text, &HalfEm);
    let banner = [rect(-10.0, 5.0, 200.0, 20.0)];
    assert_eq!(fit_line(&breaker, &banner, 0.0, 0.0, 100.0), Err(25.0));
    let empty = paragraph("");
    let breaker = LineBreaker::new(&empty, &HalfEm);
    assert!(fit_line(&breaker, &banner, 0.0, 0.0, 100.0).is_ok());
}
