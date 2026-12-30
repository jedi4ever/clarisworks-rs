//! AppleWorks 6's printed line steps (ADR 0057, `tools/emulator/spacing_lines.py`): each row is
//! a font's measured ascent and single line height, the spacing, and the baseline step
//! AppleWorks printed between two lines of the paragraph.

use super::*;
use crate::style::ParagraphFormat;

fn proportional(factor: f32) -> ParagraphFormat {
    ParagraphFormat {
        line_spacing: factor,
        ..ParagraphFormat::default()
    }
}

fn fixed(points: f32) -> ParagraphFormat {
    ParagraphFormat {
        line_height: Some(points),
        ..ParagraphFormat::default()
    }
}

/// (font, ascent, single line height, spacing, printed step).
const PROPORTIONAL: &[(&str, f32, f32, f32, f32)] = &[
    ("Arial 12", 11.0, 14.0, 1.5, 19.0),
    ("Arial 12", 11.0, 14.0, 2.0, 25.0),
    ("Arial 12", 11.0, 14.0, 2.5, 30.0),
    ("Arial 12", 11.0, 14.0, 3.0, 36.0),
    ("Helvetica 12", 9.0, 12.0, 1.5, 16.0),
    ("Helvetica 12", 9.0, 12.0, 2.0, 21.0),
    ("Helvetica 12", 9.0, 12.0, 2.5, 25.0),
    ("Helvetica 12", 9.0, 12.0, 3.0, 30.0),
    ("Times New Roman 24", 21.0, 27.0, 1.5, 37.0),
    ("Times New Roman 24", 21.0, 27.0, 2.0, 48.0),
    ("Times New Roman 24", 21.0, 27.0, 2.5, 58.0),
    ("Times New Roman 24", 21.0, 27.0, 3.0, 69.0),
];

#[test]
fn proportional_spacing_adds_whole_points_of_the_ascent_below_each_line() {
    for &(font, ascent, single, factor, step) in PROPORTIONAL {
        let (above, below) = spaced_line(ascent, single - ascent, &proportional(factor));
        assert_eq!((above, above + below), (ascent, step), "{font} at {factor} lines");
    }
}

#[test]
fn single_spacing_keeps_the_natural_line() {
    assert_eq!(spaced_line(11.0, 3.0, &proportional(1.0)), (11.0, 3.0));
}

#[test]
fn the_tallest_run_sets_the_extra_space() {
    // Arial 12 with one word of Arial 24 (ascent 22, height 28) at 1.5 and 2 lines: the line
    // after it starts 28 and 39 below (17 and 28 below the baseline, plus 11 of ascent).
    assert_eq!(spaced_line(22.0, 6.0, &proportional(1.5)).1, 17.0);
    assert_eq!(spaced_line(22.0, 6.0, &proportional(2.0)).1, 28.0);
}

#[test]
fn fixed_spacing_puts_three_quarters_above_the_baseline_whatever_the_font() {
    // Measured: 7 pt over Arial/Helvetica/Times 12 (5 above), 14 and 48 pt over Times New
    // Roman 24 (10 and 36), 24 pt over Arial 12 with a 24 pt word (18): exact, never taller.
    for (points, above) in [(7.0, 5.0), (14.0, 10.0), (24.0, 18.0), (48.0, 36.0)] {
        assert_eq!(spaced_line(22.0, 6.0, &fixed(points)), (above, points - above));
    }
}
