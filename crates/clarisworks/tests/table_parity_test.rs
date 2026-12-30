//! Cell and field values as AppleWorks shows them where the text differential found ours
//! wrong or spelled differently from libmwaw (`docs/learnings/table-parity.md`).

mod support;

use clarisworks::{parse, Encoding};
use support::table::{sheet_cell_v5, spreadsheet_document, stored};
use support::table_db::{database_document, db_number};

/// Field kind codes of the field directory: checkbox 5, multimedia 7.
const CHECKBOX: u8 = 5;
const MULTIMEDIA: u8 = 7;

#[test]
fn a_division_by_zero_prints_as_div0_and_other_errors_as_error() {
    let cells = vec![
        stored(0, 0, sheet_cell_v5(6, &[2])),
        stored(1, 0, sheet_cell_v5(6, &[1])),
    ];
    let doc = parse(&spreadsheet_document(5, &cells)).expect("parse");
    assert_eq!(doc.plain_text(Encoding::MacRoman), "#DIV/0!\t#ERROR!");
    assert_eq!(
        doc.spreadsheets[0].to_csv(Encoding::MacRoman),
        "#DIV/0!,#ERROR!\n"
    );
    let shown: Vec<_> = doc.spreadsheets[0]
        .cells
        .iter()
        .map(|c| c.shown_text(Encoding::MacRoman))
        .collect();
    assert_eq!(shown, ["#DIV/0!", "#ERROR!"]);
}

#[test]
fn checkboxes_read_as_lowercase_words_in_plain_text_and_upper_case_in_csv() {
    let fields: [(&[u8], u8); 2] = [(b"Done", CHECKBOX), (b"Paid", CHECKBOX)];
    let cells = vec![stored(0, 0, db_number(5, 1)), stored(1, 0, db_number(5, 0))];
    let doc = parse(&database_document(5, &fields, &cells)).expect("parse");
    assert_eq!(doc.plain_text(Encoding::MacRoman), "true\tfalse");
    assert_eq!(
        doc.databases[0].to_csv(Encoding::MacRoman),
        "Done,Paid\nTRUE,FALSE\n"
    );
}

#[test]
fn a_multimedia_field_holds_a_picture_id_not_text() {
    let fields: [(&[u8], u8); 2] = [(b"Item", 1), (b"Picture", MULTIMEDIA)];
    let cells = vec![stored(0, 0, db_number(5, 7)), stored(1, 0, db_number(5, 2))];
    let doc = parse(&database_document(5, &fields, &cells)).expect("parse");
    assert_eq!(doc.plain_text(Encoding::MacRoman), "7\t");
    assert_eq!(doc.databases[0].to_csv(Encoding::MacRoman), "Item,Picture\n7,\n");
}
