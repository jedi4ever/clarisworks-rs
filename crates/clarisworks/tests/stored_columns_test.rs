mod support;

use clarisworks::{parse, StoredColumn};
use support::stored_columns::{with_stored_columns, ColumnSpec};
use support::{document, text_frame, TextFrameSpec};

fn column(first_char: u32, lines: i16, used_height: i16, order: i16) -> ColumnSpec {
    ColumnSpec {
        first_char,
        width: 468,
        height: 648,
        lines,
        used_height,
        order,
    }
}

fn two_pages(generation: u8) -> Vec<u8> {
    let frame = text_frame(&TextFrameSpec::main(generation, vec![b"one\rtwo\rthree\0"]));
    let columns = [column(0, 54, 648, 0), column(8, 1, 12, 1)];
    document(generation, &[with_stored_columns(frame, generation, &columns)])
}

#[test]
fn reads_one_stored_column_per_page() {
    for generation in [4, 5, 6] {
        let doc = parse(&two_pages(generation)).expect("parse");
        let main = doc.main_text_frame().unwrap();
        assert_eq!(main.text, b"one\rtwo\rthree", "generation {generation}");
        let expected = vec![
            StoredColumn {
                first_char: 0,
                width: 468,
                height: 648,
                line_count: 54,
                used_height: 648,
                order: 0,
            },
            StoredColumn {
                first_char: 8,
                width: 468,
                height: 648,
                line_count: 1,
                used_height: 12,
                order: 1,
            },
        ];
        assert_eq!(main.stored_columns, expected, "generation {generation}");
    }
}

#[test]
fn frames_without_records_have_no_stored_columns() {
    let frame = text_frame(&TextFrameSpec::main(6, vec![b"abc\0"]));
    let doc = parse(&document(6, &[frame])).unwrap();
    assert_eq!(
        doc.main_text_frame().unwrap().stored_columns,
        Vec::<StoredColumn>::new()
    );
}

#[test]
fn columns_starting_past_the_text_or_going_back_are_dropped() {
    let frame = text_frame(&TextFrameSpec::main(6, vec![b"abc\0"]));
    let past = with_stored_columns(frame.clone(), 6, &[column(0, 1, 12, 0), column(9, 1, 12, 1)]);
    let back = with_stored_columns(frame, 6, &[column(2, 1, 12, 0), column(1, 1, 12, 1)]);
    for bytes in [past, back] {
        let doc = parse(&document(6, &[bytes])).unwrap();
        let main = doc.main_text_frame().unwrap();
        assert_eq!(main.text, b"abc");
        assert_eq!(main.stored_columns, Vec::<StoredColumn>::new());
    }
}

#[test]
fn truncating_anywhere_never_panics() {
    let bytes = two_pages(6);
    for len in 0..bytes.len() {
        let _ = parse(&bytes[..len]);
    }
}
