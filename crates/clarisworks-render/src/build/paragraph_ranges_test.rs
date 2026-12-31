use super::*;
use clarisworks::StoredColumn;

fn column(first_char: u32) -> StoredColumn {
    StoredColumn {
        first_char,
        width: 468,
        height: 648,
        line_count: 1,
        used_height: 12,
        order: 0,
    }
}

fn body(text: &[u8], starts: &[u32]) -> TextFrame {
    TextFrame {
        offset: 0,
        zone_id: 1,
        position: FramePosition::Main,
        linkable: false,
        text: text.to_vec(),
        runs: Vec::new(),
        tokens: Vec::new(),
        paragraphs: Vec::new(),
        sections: Vec::new(),
        stored_columns: starts.iter().map(|&s| column(s)).collect(),
    }
}

fn ranges(pieces: &[Piece]) -> Vec<Range<usize>> {
    pieces.iter().map(|p| p.range.clone()).collect()
}

fn columns(pieces: &[Piece]) -> Vec<u16> {
    pieces.iter().map(|p| p.stored.columns).collect()
}

fn cut(frame: &TextFrame, text: &[u8]) -> Vec<Piece> {
    cut_at_starts(paragraph_ranges(frame, text), &stored_starts(frame))
}

#[test]
fn paragraphs_end_at_returns_and_page_breaks() {
    let frame = body(b"ab\rcd\x0bef", &[]);
    let pieces = paragraph_ranges(&frame, &frame.text);
    assert_eq!(ranges(&pieces), [0..2, 3..5, 6..8]);
    assert!(pieces[2].page_break_before && !pieces[1].page_break_before);
}

#[test]
fn only_the_body_frame_has_stored_starts_after_its_first_column() {
    let mut frame = body(b"one two\rthree", &[0, 4, 8]);
    assert_eq!(stored_starts(&frame), [4, 8]);
    frame.position = FramePosition::Header;
    assert_eq!(stored_starts(&frame), Vec::<usize>::new());
}

#[test]
fn a_start_inside_a_paragraph_cuts_it() {
    let frame = body(b"one two\rthree", &[0, 4, 8]);
    let pieces = cut(&frame, &frame.text);
    assert_eq!(ranges(&pieces), [0..4, 4..7, 8..13]);
    assert_eq!(columns(&pieces), [0, 1, 1]);
    assert!(pieces[0].stored.continues && !pieces[1].stored.continues);
    assert!(pieces[1].continuation && !pieces[2].continuation);
}

#[test]
fn an_empty_column_counts_twice_at_the_next_start() {
    let frame = body(b"one\rtwo", &[0, 4, 4]);
    assert_eq!(columns(&cut(&frame, &frame.text)), [0, 2]);
    let first_empty = body(b"one\rtwo", &[0, 0, 4]);
    assert_eq!(columns(&cut(&first_empty, &first_empty.text)), [1, 1]);
}

#[test]
fn a_start_after_the_last_paragraph_adds_an_empty_one() {
    let frame = body(b"one\rtwo\r", &[0, 8]);
    let pieces = cut(&frame, &frame.text[..7]);
    assert_eq!(ranges(&pieces), [0..3, 4..7, 7..7]);
    assert_eq!(columns(&pieces), [0, 0, 1]);
}

#[test]
fn no_starts_leave_the_paragraphs_alone() {
    let frame = body(b"one\rtwo", &[0]);
    let pieces = paragraph_ranges(&frame, &frame.text);
    assert_eq!(cut_at_starts(pieces.clone(), &stored_starts(&frame)), pieces);
}
