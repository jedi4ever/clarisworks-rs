use super::*;
use crate::layout::fake::HalfEm;
use crate::style::{Alignment, Paragraph, ParagraphFormat, StyledText, TextStyle};
use clarisworks::StoredColumn;

/// A 10-point paragraph: 5 points per character with `HalfEm`.
fn paragraph(text: &str, alignment: Alignment) -> Paragraph {
    Paragraph {
        runs: vec![StyledText::plain(
            text,
            TextStyle {
                size: 10.0,
                ..TextStyle::default()
            },
        )],
        format: ParagraphFormat {
            alignment,
            ..ParagraphFormat::default()
        },
        ..Paragraph::default()
    }
}

fn column(line_count: i16) -> StoredColumn {
    StoredColumn {
        first_char: 0,
        width: 100,
        height: 12,
        line_count,
        used_height: 12,
        order: 0,
    }
}

fn room() -> Rect {
    Rect {
        x: 50.0,
        y: 0.0,
        width: 100.0,
        height: 20.0,
    }
}

#[test]
fn a_box_saved_as_one_line_widens_to_hold_its_line_centred() {
    // 21 characters: 105 points in a 100-point box, saved by AppleWorks as one line.
    let paragraphs = [paragraph("aaaaaaaaaa aaaaaaaaaa", Alignment::Center)];
    let widened = room_for_stored_lines(&[column(1)], &paragraphs, room(), &HalfEm);
    assert!((widened.width - 105.0).abs() < 1e-3, "{widened:?}");
    assert!((widened.x - 47.5).abs() < 1e-3, "{widened:?}");
}

#[test]
fn left_and_right_aligned_lines_grow_away_from_their_edge() {
    let left = [paragraph("aaaaaaaaaa aaaaaaaaaa", Alignment::Left)];
    let right = [paragraph("aaaaaaaaaa aaaaaaaaaa", Alignment::Right)];
    assert!((room_for_stored_lines(&[column(1)], &left, room(), &HalfEm).x - 50.0).abs() < 1e-3);
    assert!((room_for_stored_lines(&[column(1)], &right, room(), &HalfEm).x - 45.0).abs() < 1e-3);
}

#[test]
fn the_room_stays_when_the_saved_lines_are_more_than_the_paragraphs() {
    let paragraphs = [paragraph("aaaaaaaaaa aaaaaaaaaa", Alignment::Center)];
    assert_eq!(
        room_for_stored_lines(&[column(2)], &paragraphs, room(), &HalfEm),
        room()
    );
    assert_eq!(room_for_stored_lines(&[], &paragraphs, room(), &HalfEm), room());
    let two = [column(1), column(1)];
    assert_eq!(room_for_stored_lines(&two, &paragraphs, room(), &HalfEm), room());
}

#[test]
fn the_room_stays_when_the_line_fits_or_runs_far_past_the_box() {
    let fits = [paragraph("aaaaaaaaaa", Alignment::Center)];
    assert_eq!(
        room_for_stored_lines(&[column(1)], &fits, room(), &HalfEm),
        room()
    );
    // 41 characters, 205 points: not a rounding difference but another font.
    let far = [paragraph(&"a".repeat(41), Alignment::Center)];
    assert_eq!(room_for_stored_lines(&[column(1)], &far, room(), &HalfEm), room());
}

#[test]
fn one_word_wider_than_the_box_still_breaks() {
    // 21 characters without a space: AppleWorks prints it broken inside the word.
    let paragraphs = [paragraph(&"a".repeat(21), Alignment::Center)];
    assert_eq!(
        room_for_stored_lines(&[column(1)], &paragraphs, room(), &HalfEm),
        room()
    );
}
