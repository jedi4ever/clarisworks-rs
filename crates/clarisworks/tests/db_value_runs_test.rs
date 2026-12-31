//! The style runs a generation 4–6 database stores after a styled text value
//! (`Database::value_runs`, ADR 0068): text, a pad byte to an even length, the run count,
//! then the runs; none, a count that does not fill the value, or a value cut short.

mod support;

use clarisworks::{parse, CellValue, Database};
use support::table::stored;
use support::table_db::{database_document, db_styled, db_text, ValueRun};

const FIELDS: [(&[u8], u8); 2] = [(b"Name", 0), (b"Note", 0)];

fn run(start: u32, font: u16, face: u16, size: u8) -> ValueRun {
    ValueRun {
        start,
        font,
        face,
        size,
    }
}

fn database(generation: u8, cells: &[support::table::StoredCell]) -> Database {
    let doc = parse(&database_document(generation, &FIELDS, cells)).expect("parse");
    doc.databases.into_iter().next().expect("a database")
}

/// (record, field) and the (start, font, face, size) of each of its runs.
type Runs = Vec<((usize, usize), Vec<(u32, u16, u16, u8)>)>;

fn runs_of(db: &Database) -> Runs {
    db.value_runs
        .iter()
        .map(|(at, runs)| {
            (
                *at,
                runs.iter()
                    .map(|r| (r.start, r.font_id, r.face.0, r.size))
                    .collect(),
            )
        })
        .collect()
}

#[test]
fn one_run_is_read_in_generations_4_to_6() {
    for generation in [4u8, 5, 6] {
        let cells = vec![
            stored(0, 0, db_styled(generation, b"Ann", 1, &[run(0, 20, 1, 16)])),
            stored(1, 0, db_text(generation, b"plain")),
        ];
        let db = database(generation, &cells);
        assert_eq!(
            db.records[0][0],
            CellValue::Text(b"Ann".to_vec()),
            "generation {generation}"
        );
        assert_eq!(db.records[0][1], CellValue::Text(b"plain".to_vec()));
        assert_eq!(db.styled_values, vec![(0, 0)]);
        assert_eq!(
            runs_of(&db),
            vec![((0, 0), vec![(0, 20, 1, 16)])],
            "generation {generation}"
        );
    }
}

#[test]
fn many_runs_keep_their_order_and_records_sort_the_list() {
    let three = [run(0, 3, 0, 12), run(2, 4, 1, 14), run(5, 3, 2, 9)];
    let cells = vec![
        stored(0, 4, db_styled(5, b"second", 3, &three)),
        stored(1, 1, db_styled(5, b"Anne", 1, &[run(0, 2, 0, 10)])),
    ];
    let db = database(5, &cells);
    assert_eq!(
        runs_of(&db),
        vec![
            ((0, 1), vec![(0, 2, 0, 10)]),
            ((1, 0), vec![(0, 3, 0, 12), (2, 4, 1, 14), (5, 3, 2, 9)]),
        ]
    );
}

#[test]
fn no_runs_or_a_count_that_does_not_fill_the_value_give_none() {
    let cells = vec![
        stored(0, 0, db_styled(5, b"none", 0, &[])),
        stored(0, 1, db_styled(5, b"short", 2, &[run(0, 20, 0, 12)])),
        stored(
            0,
            2,
            db_styled(5, b"long", 1, &[run(0, 20, 0, 12), run(1, 21, 0, 12)]),
        ),
        stored(
            0,
            3,
            db_styled(5, b"out of order", 2, &[run(4, 20, 0, 12), run(1, 21, 0, 12)]),
        ),
    ];
    let db = database(5, &cells);
    // Still styled text, without runs.
    assert_eq!(db.styled_values, vec![(0, 0), (1, 0), (2, 0), (3, 0)]);
    assert_eq!(db.records[1][0], CellValue::Text(b"short".to_vec()));
    assert_eq!(runs_of(&db), Runs::new());
}

#[test]
fn a_value_cut_short_gives_no_runs() {
    // The size word stops after the text's pad byte: no run count.
    let mut no_count = db_styled(5, b"abc", 1, &[]);
    no_count.truncate(no_count.len() - 2);
    let size = u16::try_from(no_count.len() - 2).unwrap();
    no_count[..2].copy_from_slice(&size.to_be_bytes());
    // A size word reaching into the next value of its column.
    let mut overrun = db_styled(5, b"Ann", 1, &[run(0, 20, 1, 16)]);
    let size = u16::from_be_bytes([overrun[0], overrun[1]]) + 8;
    overrun[..2].copy_from_slice(&size.to_be_bytes());
    let cells = vec![
        stored(0, 0, no_count),
        stored(0, 1, overrun),
        stored(1, 1, db_text(5, b"kept")),
        stored(0, 2, db_styled(5, b"next", 1, &[run(0, 9, 0, 10)])),
    ];
    let db = database(5, &cells);
    assert_eq!(db.records[1][1], CellValue::Text(b"kept".to_vec()));
    assert_eq!(runs_of(&db), vec![((2, 0), vec![(0, 9, 0, 10)])]);
}

#[test]
fn older_generations_store_no_runs_with_their_values() {
    // Generation 2 values have no size word: the same bytes after the flag word are not runs.
    let styled = db_styled(5, b"Ann", 1, &[run(0, 20, 1, 16)]);
    let db = database(2, &[stored(0, 0, styled[2..].to_vec())]);
    assert_eq!(db.styled_values, vec![(0, 0)]);
    assert_eq!(runs_of(&db), Runs::new());
}
