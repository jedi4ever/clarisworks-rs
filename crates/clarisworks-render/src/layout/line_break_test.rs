use super::*;
use crate::layout::fake::HalfEm;
use crate::style::{Alignment, Paragraph, ParagraphFormat, StyledText, TextStyle};

/// Paragraph of one 10 pt run: every character is 5 pt wide.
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

fn texts(lines: &[BrokenLine]) -> Vec<String> {
    lines
        .iter()
        .map(|l| l.segments.iter().map(|s| s.text.as_str()).collect())
        .collect()
}

#[test]
fn short_text_stays_on_one_line() {
    let lines = break_paragraph(&paragraph("hello world"), 100.0, &HalfEm);
    assert_eq!(texts(&lines), ["hello world"]);
    assert!((lines[0].content_width - 55.0).abs() < 0.001);
}

#[test]
fn breaks_after_the_last_space_that_fits() {
    // 30 pt = 6 characters per line.
    let lines = break_paragraph(&paragraph("aaa bbb ccc"), 30.0, &HalfEm);
    assert_eq!(texts(&lines), ["aaa ", "bbb ", "ccc"]);
    assert!(
        (lines[0].content_width - 15.0).abs() < 0.001,
        "trailing space not counted"
    );
}

#[test]
fn breaks_a_word_longer_than_the_line() {
    let lines = break_paragraph(&paragraph("abcdefghij"), 20.0, &HalfEm);
    assert_eq!(texts(&lines), ["abcd", "efgh", "ij"]);
}

#[test]
fn breaks_after_a_hyphen_inside_a_word() {
    // AppleWorks breaks "self-contained" after the hyphen (emulator prints, 2,860 line ends
    // in 194 private documents); 45 pt = 9 characters per line.
    let lines = break_paragraph(&paragraph("a self-contained"), 45.0, &HalfEm);
    assert_eq!(texts(&lines), ["a self-", "contained"]);
    let lines = break_paragraph(&paragraph("a - b -c"), 15.0, &HalfEm);
    assert_eq!(
        texts(&lines),
        ["a - ", "b ", "-c"],
        "a lone or leading hyphen is no break"
    );
}

#[test]
fn a_line_too_narrow_for_one_character_still_progresses() {
    let lines = break_paragraph(&paragraph("abc"), 1.0, &HalfEm);
    assert_eq!(texts(&lines), ["a", "b", "c"]);
}

#[test]
fn soft_line_break_starts_a_new_line() {
    let lines = break_paragraph(&paragraph("one\ntwo"), 100.0, &HalfEm);
    assert_eq!(texts(&lines), ["one", "two"]);
}

#[test]
fn empty_paragraph_has_one_line_with_height() {
    let lines = break_paragraph(&Paragraph::default(), 100.0, &HalfEm);
    assert_eq!(lines.len(), 1);
    assert_eq!(lines[0].segments.len(), 0);
    assert!((lines[0].height() - 12.0).abs() < 0.001);
}

#[test]
fn tab_moves_to_the_next_stop_and_splits_segments() {
    let lines = break_paragraph(&paragraph("ab\tc"), 200.0, &HalfEm);
    let segments = &lines[0].segments;
    assert_eq!(segments.len(), 2);
    assert_eq!(segments[1].text, "c");
    assert!((segments[1].x - 36.0).abs() < 0.001);
}

#[test]
fn styles_become_separate_segments_with_tallest_metrics() {
    let mut p = paragraph("ab");
    p.runs.push(StyledText::plain(
        "CD",
        TextStyle {
            size: 20.0,
            ..TextStyle::default()
        },
    ));
    let lines = break_paragraph(&p, 200.0, &HalfEm);
    assert_eq!(texts(&lines), ["abCD"]);
    assert_eq!(lines[0].segments.len(), 2);
    assert!((lines[0].segments[1].x - 10.0).abs() < 0.001);
    assert!((lines[0].ascent - 16.0).abs() < 0.001);
}

#[test]
fn alignment_and_indents_shift_lines() {
    let mut p = paragraph("abcd");
    p.format = ParagraphFormat {
        alignment: Alignment::Right,
        right_indent: 10.0,
        ..ParagraphFormat::default()
    };
    let right = break_paragraph(&p, 100.0, &HalfEm);
    assert!((right[0].segments[0].x - 70.0).abs() < 0.001);
    p.format.alignment = Alignment::Center;
    let center = break_paragraph(&p, 100.0, &HalfEm);
    assert!((center[0].segments[0].x - 35.0).abs() < 0.001);
    p.format = ParagraphFormat {
        left_indent: 20.0,
        first_line_indent: 10.0,
        ..ParagraphFormat::default()
    };
    p.runs[0].text = "aaa bbb".into();
    let indented = break_paragraph(&p, 60.0, &HalfEm);
    assert!((indented[0].segments[0].x - 30.0).abs() < 0.001);
    assert!((indented[1].segments[0].x - 20.0).abs() < 0.001);
}

fn with_object(mut p: Paragraph, width: f32, height: f32) -> Paragraph {
    let object = crate::inline_object::InlineObject {
        width,
        height,
        items: Vec::new(),
        text_boxes: Vec::new(),
    };
    p.runs.push(StyledText {
        text: crate::inline_object::OBJECT_CHARACTER.to_string(),
        style: p.runs[0].style,
        inline: Some(std::sync::Arc::new(object)),
        field: None,
    });
    p
}

#[test]
fn inline_objects_are_boxes_as_tall_as_the_object() {
    let mut p = with_object(paragraph("ab"), 30.0, 40.0);
    p.runs.push(StyledText::plain("cd", p.runs[0].style));
    let lines = break_paragraph(&p, 200.0, &HalfEm);
    assert_eq!(lines.len(), 1);
    let segments = &lines[0].segments;
    assert_eq!(segments.len(), 3);
    assert!(segments[1].inline.is_some());
    assert!((segments[1].x - 10.0).abs() < 0.001 && (segments[1].width - 30.0).abs() < 0.001);
    assert!((segments[2].x - 40.0).abs() < 0.001);
    assert!((lines[0].ascent - 40.0).abs() < 0.001);
}

#[test]
fn inline_objects_wrap_like_words() {
    let p = with_object(with_object(paragraph("ab "), 30.0, 10.0), 30.0, 10.0);
    let lines = break_paragraph(&p, 50.0, &HalfEm);
    assert_eq!(lines.len(), 2);
    assert_eq!(lines[1].segments.len(), 1);
}

#[test]
fn the_paragraph_mark_counts_for_the_last_line_height() {
    // HalfEm: ascent 0.8, descent 0.2 of the size; a 20 pt return under 10 pt text.
    let mark = TextStyle {
        size: 20.0,
        ..TextStyle::default()
    };
    let with_mark = Paragraph {
        mark_style: Some(mark),
        ..paragraph("aaa bbb ccc")
    };
    let lines = break_paragraph(&with_mark, 30.0, &HalfEm);
    assert_eq!(texts(&lines), ["aaa ", "bbb ", "ccc"]);
    assert!((lines[0].ascent - 8.0).abs() < 0.001, "not on earlier lines");
    assert!(
        (lines[2].ascent - 16.0).abs() < 0.001,
        "the last line holds the mark"
    );
    assert!((lines[2].below - 4.0).abs() < 0.001);
}
