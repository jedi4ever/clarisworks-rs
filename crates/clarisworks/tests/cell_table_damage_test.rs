//! Damaged cell tables (`CTAB` > `COLM` > `CHNK`): a column or chunk that does not validate
//! ends the walk and the columns read before it stay; a root that does not validate is no
//! table at all.

mod support;

use clarisworks::{parse, Document};
use support::table::{pascal, sheet_cell_v5, spreadsheet_document, stored};

/// Column A rows 1 and 2, column B row 1.
fn sheet() -> Vec<u8> {
    let text = |t: &[u8]| sheet_cell_v5(3, &pascal(t));
    spreadsheet_document(
        5,
        &[
            stored(0, 0, text(b"a1")),
            stored(0, 1, text(b"a2")),
            stored(1, 0, text(b"b1")),
        ],
    )
}

fn tags(bytes: &[u8], tag: [u8; 4]) -> Vec<usize> {
    bytes
        .windows(4)
        .enumerate()
        .filter(|(_, w)| *w == tag)
        .map(|(at, _)| at)
        .collect()
}

/// (column, row) of every cell read, sorted.
fn cells(bytes: &[u8]) -> Option<Vec<(u32, u32)>> {
    let doc: Document = parse(bytes).unwrap();
    let sheet = doc.spreadsheets.first()?;
    let mut cells: Vec<(u32, u32)> = sheet.cells.iter().map(|c| (c.column, c.row)).collect();
    cells.sort_unstable();
    Some(cells)
}

#[test]
fn the_undamaged_table_has_three_cells() {
    assert_eq!(cells(&sheet()), Some(vec![(0, 0), (0, 1), (1, 0)]));
}

#[test]
fn a_damaged_column_keeps_the_columns_before_it() {
    let mut bytes = sheet();
    let second = tags(&bytes, *b"COLM")[1];
    bytes[second] = b'X';
    assert_eq!(cells(&bytes), Some(vec![(0, 0), (0, 1)]));
}

/// The sheet with the first chunk's `CHNK` body changed by `damage` (offsets from the tag).
fn with_first_chunk(damage: impl FnOnce(&mut [u8])) -> Vec<u8> {
    let mut bytes = sheet();
    let chunk = tags(&bytes, *b"CHNK")[0];
    damage(&mut bytes[chunk..]);
    bytes
}

#[test]
fn a_damaged_first_chunk_leaves_no_cells() {
    let renamed = with_first_chunk(|c| c[0] = b'X');
    assert_eq!(cells(&renamed), Some(vec![]));
    // Three cells announced, two offsets present.
    let miscounted = with_first_chunk(|c| c[5] = 3);
    assert_eq!(cells(&miscounted), Some(vec![]));
    // Rows 1 and 2 at the same offset.
    let doubled = with_first_chunk(|c| {
        let (row0, row1) = (12, 14);
        let first = [c[row0], c[row0 + 1]];
        c[row1..row1 + 2].copy_from_slice(&first);
    });
    assert_eq!(cells(&doubled), Some(vec![]));
    // An offset inside the chunk header.
    let inside = with_first_chunk(|c| c[12..14].copy_from_slice(&10u16.to_be_bytes()));
    assert_eq!(cells(&inside), Some(vec![]));
}

#[test]
fn a_root_of_the_wrong_length_is_no_table() {
    let mut bytes = sheet();
    let root = tags(&bytes, *b"CTAB")[0];
    bytes[root - 1] = 0x09;
    assert_eq!(cells(&bytes), None);
}
