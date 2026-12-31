use super::{columns_hold, columns_may_be_stale};
use crate::layout::fake::HalfEm;
use crate::style::{Paragraph, StoredBreak, StyledText, TextStyle};
use clarisworks::{Generation, StoredColumn};

/// A paragraph of `text` (5 points a character) starting `columns` saved columns.
fn paragraph(text: &str, columns: u16) -> Paragraph {
    Paragraph {
        runs: vec![StyledText::plain(
            text,
            TextStyle {
                size: 10.0,
                ..TextStyle::default()
            },
        )],
        stored: StoredBreak {
            columns,
            continues: false,
            saved_layout: true,
        },
        ..Paragraph::default()
    }
}

fn column(line_count: i16) -> StoredColumn {
    StoredColumn {
        first_char: 0,
        width: 100,
        height: 600,
        line_count,
        used_height: 0,
        order: 0,
    }
}

#[test]
fn saved_columns_hold_while_their_line_counts_are_ours() {
    // 100 points hold 20 characters: the first paragraph breaks into two lines.
    let paragraphs = [
        paragraph(&"aaaa ".repeat(6), 0),
        paragraph("bb", 0),
        paragraph("cc", 1),
    ];
    assert!(columns_hold(&paragraphs, &[column(3), column(2)], &HalfEm));
    // The last column also counts the empty line after the final return: not checked.
    assert!(columns_hold(&paragraphs, &[column(3), column(1)], &HalfEm));
}

#[test]
fn a_saved_column_of_another_line_count_is_stale() {
    // Public "Telesales Script - Inbound": saved with 50 lines, our (and AppleWorks 6's)
    // lines are 49, so AppleWorks prints more on the page than the saved column held.
    let paragraphs = [
        paragraph(&"aaaa ".repeat(6), 0),
        paragraph("bb", 0),
        paragraph("cc", 1),
    ];
    assert!(!columns_hold(&paragraphs, &[column(4), column(2)], &HalfEm));
}

#[test]
fn only_files_saved_before_appleworks_6_can_hold_stale_columns() {
    // AppleWorks 6 saved the layout it prints: a line count of ours that differs is our break.
    assert!(!columns_may_be_stale(Generation::AppleWorks6));
    assert!(columns_may_be_stale(Generation::ClarisWorks5));
    assert!(columns_may_be_stale(Generation::ClarisWorks4));
}

#[test]
fn more_column_starts_than_saved_columns_is_not_checked() {
    // A paragraph past the last saved column: a layout we cannot compare, so it holds.
    let paragraphs = [paragraph("aa", 0), paragraph("bb", 1), paragraph("cc", 1)];
    assert!(columns_hold(&paragraphs, &[column(9), column(9)], &HalfEm));
    assert!(!columns_hold(&paragraphs[..2], &[column(9), column(9)], &HalfEm));
}
