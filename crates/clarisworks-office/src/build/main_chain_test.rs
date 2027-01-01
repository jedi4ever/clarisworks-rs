use super::*;
use clarisworks_render::model::{TextBlock, TextLine, TextSegment};
use clarisworks_render::style::{StyledText, TextStyle};

fn block(page: usize, rect: Rect, text: &str) -> PlacedItem {
    let segment = TextSegment {
        x: 0.0,
        width: 0.0,
        text: text.into(),
        style: TextStyle::default(),
        inline: None,
        field: None,
    };
    let line = TextLine {
        segments: vec![segment],
        ..TextLine::default()
    };
    let block = TextBlock {
        rect,
        lines: vec![line],
        ..TextBlock::default()
    };
    PlacedItem {
        page,
        item: RenderItem::TextBlock(block),
    }
}

#[test]
fn blocks_of_the_body_inside_its_frames_are_left_out() {
    let frame = Rect {
        x: 72.0,
        y: 72.0,
        width: 468.0,
        height: 648.0,
    };
    let rects = [(1, frame)];
    let run = StyledText::plain("Dear reader, hello", TextStyle::default());
    let body = squeezed(&[Paragraph {
        runs: vec![run],
        ..Paragraph::default()
    }]);
    // The body's own block is laid out in the whole frame.
    let inside = frame;
    assert!(in_frames(&block(1, inside, "reader, hello"), &rects, &body));
    assert!(
        !in_frames(&block(1, inside, "Company Name"), &rects, &body),
        "a text box over the body"
    );
    assert!(
        !in_frames(&block(0, inside, "hello"), &rects, &body),
        "another page"
    );
    let elsewhere = Rect {
        x: 500.0,
        y: 700.0,
        width: 100.0,
        height: 50.0,
    };
    assert!(
        !in_frames(&block(1, elsewhere, "hello"), &rects, &body),
        "mostly outside"
    );
}

#[test]
fn a_letterhead_whose_words_the_body_also_has_stays_placed() {
    // Letter Referral (public stationery): a spaced "C O M P A N Y" / "N A M E" letterhead
    // drawn inside the body's page frame, whose body mentions "[COMPANY]" and "[NAME]".
    let frame = Rect {
        x: 72.0,
        y: 36.0,
        width: 468.0,
        height: 705.0,
    };
    let rects = [(0, frame)];
    let run = StyledText::plain("[DATE] [COMPANY] Dear [NAME]: Thank you", TextStyle::default());
    let body = squeezed(&[Paragraph {
        runs: vec![run],
        ..Paragraph::default()
    }]);
    let letterhead = Rect {
        x: 74.1,
        y: 43.0,
        width: 453.6,
        height: 26.8,
    };
    assert!(!in_frames(
        &block(0, letterhead, "C    O    M    P    A    N    Y"),
        &rects,
        &body
    ));
    assert!(!in_frames(&block(0, letterhead, "N  A  M  E"), &rects, &body));
    assert!(
        in_frames(&block(0, frame, "[DATE] [COMPANY] Dear [NAME]:"), &rects, &body),
        "the body's own block fills its frame"
    );
    let long = "[DATE] [COMPANY] Dear [NAME]: Thank you";
    assert!(
        in_frames(&block(0, letterhead, long), &rects, &body),
        "a long run of the body's text is the body whatever its box"
    );
}
