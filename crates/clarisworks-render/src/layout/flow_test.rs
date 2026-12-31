use super::*;
use crate::layout::fake::HalfEm;
use crate::model::Rect;
use crate::style::{SectionStart, StyledText, TextStyle};

fn line_paragraph(text: &str) -> Paragraph {
    let style = TextStyle {
        size: 10.0,
        ..TextStyle::default()
    };
    Paragraph {
        runs: vec![StyledText::plain(text, style)],
        ..Paragraph::default()
    }
}

fn area() -> Rect {
    Rect {
        x: 72.0,
        y: 72.0,
        width: 100.0,
        height: 25.0,
    }
}

#[test]
fn lines_continue_on_the_next_page() {
    let paragraphs: Vec<_> = (0..5).map(|i| line_paragraph(&format!("p{i}"))).collect();
    let mut cursor = PageCursor::new(area());
    let placed = flow_paragraphs(&paragraphs, &HalfEm, &mut cursor);
    let pages: Vec<usize> = placed.iter().map(|(page, _)| *page).collect();
    assert_eq!(pages, [0, 0, 1, 1, 2]);
    assert_eq!(cursor.page_count(), 3);
    // Baseline = top + ascent (0.8 of 10 pt).
    assert!((placed[1].1.baseline - 90.0).abs() < 0.001);
    assert!((placed[1].1.segments[0].x - 72.0).abs() < 0.001);
}

#[test]
fn page_break_before_starts_a_page() {
    let mut second = line_paragraph("b");
    second.page_break_before = true;
    let mut cursor = PageCursor::new(area());
    let placed = flow_paragraphs(&[line_paragraph("a"), second], &HalfEm, &mut cursor);
    assert_eq!(placed[1].0, 1);
    assert!((placed[1].1.baseline - 80.0).abs() < 0.001);
}

#[test]
fn a_saved_column_start_moves_on_even_with_room_left() {
    let mut second = line_paragraph("b");
    second.stored.columns = 1;
    let mut first = line_paragraph("a");
    first.stored.columns = 1; // at the top of the page already: no blank page
    let mut cursor = PageCursor::new(area());
    let placed = flow_paragraphs(&[first, second], &HalfEm, &mut cursor);
    let pages: Vec<usize> = placed.iter().map(|(page, _)| *page).collect();
    assert_eq!(pages, [0, 1]);
}

#[test]
fn sections_set_columns_and_column_breaks_move_to_the_next() {
    let mut first = line_paragraph("a");
    first.section = Some(SectionStart {
        columns: vec![(0.0, 40.0), (60.0, 40.0)],
        new_page: false,
    });
    let mut broken = line_paragraph("b");
    broken.column_break_before = true;
    let paragraphs = [line_paragraph("top"), first, broken, line_paragraph("c")];
    let mut cursor = PageCursor::new(area());
    let placed = flow_paragraphs(&paragraphs, &HalfEm, &mut cursor);
    let at: Vec<(usize, f32, f32)> = placed
        .iter()
        .map(|(page, line)| (*page, line.segments[0].x, line.baseline))
        .collect();
    // "a" below "top" in column 1; "b" breaks to column 2 at the section top.
    assert_eq!(
        at,
        [
            (0, 72.0, 80.0),
            (0, 72.0, 90.0),
            (0, 132.0, 90.0),
            (1, 72.0, 80.0)
        ]
    );
}

#[test]
fn lines_wrap_around_page_objects_and_skip_past_wide_ones() {
    let mut cursor = PageCursor::new(area());
    // A banner's keep-out box across the first page's top 8 points, on page 0 only.
    let banner = Rect {
        x: 0.0,
        y: 72.0,
        width: 400.0,
        height: 8.0,
    };
    cursor.set_obstacles(vec![(0, banner)]);
    let placed = flow_paragraphs(&[line_paragraph("a"), line_paragraph("b")], &HalfEm, &mut cursor);
    // Below the banner: top 80, baseline 88.
    assert!((placed[0].1.baseline - 88.0).abs() < 0.001);
    assert_eq!(placed[1].0, 1, "the second line no longer fits page 0");
    assert!((placed[1].1.baseline - 80.0).abs() < 0.001);
}

#[test]
fn a_column_break_in_one_column_is_ignored() {
    let mut broken = line_paragraph("b");
    broken.column_break_before = true;
    let mut cursor = PageCursor::new(area());
    let placed = flow_paragraphs(&[line_paragraph("a"), broken], &HalfEm, &mut cursor);
    assert_eq!(placed[1].0, 0);
}

fn marked(text: &str, number: usize) -> Paragraph {
    let mut paragraph = line_paragraph(text);
    paragraph.runs.push(StyledText {
        field: Some(crate::run_field::RunField::NoteAnchor { number }),
        ..StyledText::plain("1", paragraph.runs[0].style)
    });
    paragraph
}

fn tall_area() -> Rect {
    Rect {
        height: 40.0,
        ..area()
    }
}

#[test]
fn a_note_takes_its_height_from_the_bottom_of_its_marks_page() {
    let mut notes = PageNotes::new(vec![(1, vec![line_paragraph("note")])], tall_area(), &HalfEm);
    let mut cursor = PageCursor::new(tall_area());
    let paragraphs = [line_paragraph("a"), marked("b", 1), line_paragraph("c")];
    let placed = flow_paragraphs_with_notes(&paragraphs, &HalfEm, &mut cursor, Some(&mut notes));
    let pages: Vec<usize> = placed.iter().map(|(page, _)| *page).collect();
    // "c" would fit below "b" without the note (9 pt rule + 10 pt line at the bottom).
    assert_eq!(pages, [0, 0, 1]);
    assert_eq!(notes.pages(), [0]);
}

#[test]
fn a_mark_whose_note_does_not_fit_moves_to_the_next_page() {
    let mut notes = PageNotes::new(vec![(1, vec![line_paragraph("note")])], tall_area(), &HalfEm);
    let mut cursor = PageCursor::new(tall_area());
    let paragraphs = [line_paragraph("a"), line_paragraph("b"), marked("c", 1)];
    let placed = flow_paragraphs_with_notes(&paragraphs, &HalfEm, &mut cursor, Some(&mut notes));
    let pages: Vec<usize> = placed.iter().map(|(page, _)| *page).collect();
    assert_eq!(pages, [0, 0, 1]);
    assert_eq!(notes.pages(), [1], "the note follows its mark");
}

#[test]
fn a_line_between_objects_too_close_for_it_stops_searching_after_eight_tries() {
    // Banners 2 points tall with 1-point gaps: no gap takes a 10-point line, so each try
    // only moves below the next banner; after eight the line is placed where it got to.
    let mut cursor = PageCursor::new(Rect {
        height: 200.0,
        ..area()
    });
    let banners = (0..30u8).map(|i| {
        let banner = Rect {
            x: 0.0,
            y: 72.0 + 3.0 * f32::from(i),
            width: 400.0,
            height: 2.0,
        };
        (0, banner)
    });
    cursor.set_obstacles(banners.collect());
    let placed = flow_paragraphs(&[line_paragraph("a")], &HalfEm, &mut cursor);
    assert_eq!(placed[0].0, 0);
    // Below the eighth banner (72 + 7 * 3 + 2 = 95): baseline 95 + 8.
    assert!(
        (placed[0].1.baseline - 103.0).abs() < 0.001,
        "{}",
        placed[0].1.baseline
    );
    assert_eq!(placed[0].1.segments[0].text, "a");
}
