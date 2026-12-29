use super::{fit_line, free_span, Span, WRAP_GUTTER};
use crate::layout::fake::HalfEm;
use crate::layout::LineBreaker;
use crate::model::Rect;
use crate::style::{Paragraph, StyledText, TextStyle};

fn rect(x: f32, y: f32, width: f32, height: f32) -> Rect {
    Rect { x, y, width, height }
}

#[test]
fn lines_beside_an_object_take_the_wider_side() {
    let picture = [rect(100.0, 50.0, 40.0, 40.0)];
    // Above and below the object (with its gutter) the line is free.
    assert_eq!(free_span(&picture, 30.0, 10.0, 0.0, 300.0), Span::Full);
    assert_eq!(free_span(&picture, 94.0, 10.0, 0.0, 300.0), Span::Full);
    // Beside it: the right side (140 + gutter to 300) is wider than the left.
    let right = 140.0 + WRAP_GUTTER;
    assert_eq!(
        free_span(&picture, 60.0, 10.0, 0.0, 300.0),
        Span::Part(right, 300.0 - right)
    );
    // An object outside the block does not matter.
    assert_eq!(free_span(&picture, 60.0, 10.0, 200.0, 100.0), Span::Full);
}

#[test]
fn an_object_across_the_block_pushes_the_line_below_it() {
    let banner = [rect(0.0, 50.0, 300.0, 20.0)];
    assert_eq!(
        free_span(&banner, 55.0, 10.0, 10.0, 280.0),
        Span::Blocked(70.0 + WRAP_GUTTER)
    );
}

#[test]
fn fit_line_breaks_for_the_room_beside_the_object() {
    let style = TextStyle {
        size: 10.0,
        ..TextStyle::default()
    };
    let paragraph = Paragraph {
        runs: vec![StyledText::plain("aaaa bbbb cccc dddd", style)],
        ..Paragraph::default()
    };
    let breaker = LineBreaker::new(&paragraph, &HalfEm);
    // 5 pt per character: the whole paragraph is 95 pt; beside the object 50 pt are left,
    // room for two words.
    let object = [rect(-10.0, 0.0, 57.0, 30.0)];
    let (line, next, x) = fit_line(&breaker, &object, 0.0, 0.0, 100.0).unwrap();
    assert_eq!(x, 47.0 + WRAP_GUTTER);
    assert_eq!(line.segments[0].text, "aaaa bbbb ");
    assert_eq!(next, 10);
    let (line, _, x) = fit_line(&breaker, &[], 0.0, 0.0, 100.0).unwrap();
    assert_eq!((x, line.segments[0].text.as_str()), (0.0, "aaaa bbbb cccc dddd"));
}
