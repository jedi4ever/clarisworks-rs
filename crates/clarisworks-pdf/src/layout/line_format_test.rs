//! Justified lines, aligned tab stops and fixed line heights (10 pt text: 5 pt characters).

use super::*;
use crate::layout::fake::HalfEm;
use crate::style::{Alignment, Paragraph, ParagraphFormat, StyledText, TabAlignment, TabStop, TextStyle};

fn paragraph(text: &str, format: ParagraphFormat) -> Paragraph {
    Paragraph {
        runs: vec![StyledText {
            text: text.into(),
            style: TextStyle {
                size: 10.0,
                ..TextStyle::default()
            },
        }],
        format,
        ..Paragraph::default()
    }
}

fn stop(position: f32, alignment: TabAlignment) -> ParagraphFormat {
    ParagraphFormat {
        tabs: vec![TabStop {
            position,
            alignment,
            decimal: '.',
        }],
        ..ParagraphFormat::default()
    }
}

/// (text, x, width) of every segment of a line.
fn pieces(line: &BrokenLine) -> Vec<(String, f32, f32)> {
    line.segments
        .iter()
        .map(|s| (s.text.clone(), s.x, s.width))
        .collect()
}

#[test]
fn justified_lines_reach_the_right_edge_but_the_last_does_not() {
    let format = ParagraphFormat {
        alignment: Alignment::Justify,
        ..ParagraphFormat::default()
    };
    // 50 pt = 10 characters: "aa bb cc " fits (40 pt of content), "dd" goes on.
    let lines = break_paragraph(&paragraph("aa bb cc dd", format), 50.0, &HalfEm);
    assert_eq!(lines.len(), 2);
    let first = &lines[0].segments;
    let last = first.last().unwrap();
    let right = last.x + last.width - 5.0; // the trailing space hangs
    assert!((right - 50.0).abs() < 0.01, "{:?}", pieces(&lines[0]));
    assert!((first[0].x).abs() < 0.01);
    assert!((lines[1].segments[0].x).abs() < 0.01, "last line stays left");
}

#[test]
fn right_centre_and_decimal_tabs_align_the_following_text() {
    let right = break_paragraph(
        &paragraph("a\tbcd", stop(100.0, TabAlignment::Right)),
        200.0,
        &HalfEm,
    );
    assert_eq!(pieces(&right[0])[1], ("bcd".into(), 85.0, 15.0));
    let centre = break_paragraph(
        &paragraph("a\tbcde", stop(100.0, TabAlignment::Center)),
        200.0,
        &HalfEm,
    );
    assert!((centre[0].segments[1].x - 90.0).abs() < 0.01);
    let decimal = break_paragraph(
        &paragraph("a\t12.50", stop(100.0, TabAlignment::Decimal)),
        200.0,
        &HalfEm,
    );
    assert!(
        (decimal[0].segments[1].x - 90.0).abs() < 0.01,
        "{:?}",
        pieces(&decimal[0])
    );
    let no_point = break_paragraph(
        &paragraph("a\t125", stop(100.0, TabAlignment::Decimal)),
        200.0,
        &HalfEm,
    );
    assert!((no_point[0].segments[1].x - 85.0).abs() < 0.01);
    // Text wider than the room before the stop starts where the tab is.
    let wide = break_paragraph(
        &paragraph("abc\tdefghijklmnopqrstuvwxyz", stop(20.0, TabAlignment::Right)),
        300.0,
        &HalfEm,
    );
    assert!((wide[0].segments[1].x - 15.0).abs() < 0.01);
}

#[test]
fn a_fixed_line_height_replaces_the_natural_one() {
    let format = ParagraphFormat {
        line_height: Some(30.0),
        ..ParagraphFormat::default()
    };
    let lines = break_paragraph(&paragraph("abc", format), 100.0, &HalfEm);
    assert!((lines[0].height() - 30.0).abs() < 0.01);
}

#[test]
fn indents_wider_than_the_block_still_leave_room() {
    let format = ParagraphFormat {
        left_indent: 500.0,
        ..ParagraphFormat::default()
    };
    let lines = break_paragraph(&paragraph("abc def", format), 200.0, &HalfEm);
    assert_eq!(lines.len(), 1, "not one character per line");
    assert!(lines[0].segments[0].x + lines[0].segments[0].width <= 200.0 + 0.01);
}
