//! A line beside wrap objects (ADR 0061, 0064) whose height decides which objects it meets:
//! `fit_line` settles the height in a few rounds and, when it never settles, keeps the line
//! that fits beside every object the taller reading meets; a soft line break ends the line
//! in the stretch it falls in.

use clarisworks_render::internals::layout::{fit_line, LineBreaker, LineMetrics, TextMeasure};
use clarisworks_render::model::Rect;
use clarisworks_render::style::{Paragraph, StyledText, TextStyle};

/// Every character is half the size wide; ascent and descent 0.8 and 0.2 of the size, so a
/// line is as tall as its largest run.
struct HalfEm;

impl TextMeasure for HalfEm {
    fn advance(&self, style: &TextStyle, _ch: char) -> f32 {
        style.size / 2.0
    }
    fn metrics(&self, style: &TextStyle) -> LineMetrics {
        LineMetrics {
            ascent: style.size * 0.8,
            descent: style.size * 0.2,
            leading: 0.0,
        }
    }
}

fn run(text: &str, size: f32) -> StyledText {
    StyledText::plain(
        text,
        TextStyle {
            size,
            ..TextStyle::default()
        },
    )
}

fn rect(x: f32, y: f32, width: f32, height: f32) -> Rect {
    Rect { x, y, width, height }
}

fn texts(line: &clarisworks_render::internals::layout::BrokenLine) -> Vec<(f32, String)> {
    line.segments.iter().map(|s| (s.x, s.text.clone())).collect()
}

/// A post at x 30-40 down the whole block, and a box right of x 60 from y 15 on: a line 10
/// tall misses the box, one 30 tall meets it.
fn post_and_box() -> [Rect; 2] {
    [rect(30.0, 0.0, 10.0, 100.0), rect(60.0, 15.0, 140.0, 50.0)]
}

#[test]
fn a_line_whose_big_word_flips_the_objects_it_meets_keeps_to_the_taller_lines_stretches() {
    // "BB" is 30 pt: with it the line is 30 tall and meets the box, leaving 20 pt right of
    // the post, too narrow for "BB"; without it the line is 10 tall, misses the box and has
    // room for "BB" again. The rounds never settle: the line is the one that fits beside
    // both objects, "aaaa " alone left of the post, 10 tall.
    let text = Paragraph {
        runs: vec![run("aaaa ", 10.0), run("BB ", 30.0), run("cccc dddd", 10.0)],
        ..Paragraph::default()
    };
    let breaker = LineBreaker::new(&text, &HalfEm);
    let (line, next) = fit_line(&breaker, &post_and_box(), 0.0, 0.0, 200.0).expect("a line");
    assert_eq!(texts(&line), [(0.0, "aaaa ".to_string())]);
    assert_eq!((next, line.height()), (5, 10.0));
}

#[test]
fn a_soft_line_break_beside_an_object_ends_the_line_left_of_it() {
    let text = Paragraph {
        runs: vec![run("aaaa\nbbbb cccc", 10.0)],
        ..Paragraph::default()
    };
    let breaker = LineBreaker::new(&text, &HalfEm);
    let post = [rect(50.0, 0.0, 5.0, 100.0)];
    let (line, next) = fit_line(&breaker, &post, 0.0, 0.0, 200.0).expect("a line");
    // Room for "bbbb cccc" right of the post, but the break sends it to the next line.
    assert_eq!(next, 5);
    assert!(line.segments.iter().all(|s| s.x < 50.0), "{:?}", texts(&line));
}
