//! Spreadsheet number formats: the cell's style → style definition → `CELL` record (v4–6),
//! or the format nibble of the cell header (v1–3); applied when cells are written.

mod support;

use clarisworks::{parse, CellAlignment, DateFormat, NumberFormat, TimeFormat};
use support::cell_format::{cell_format_record, styled_cell_v5, styled_spreadsheet};
use support::table::{extended, spreadsheet_document, stored};

fn number(value: i64) -> Vec<u8> {
    extended(value).to_vec()
}

#[test]
fn resolves_each_cell_format_through_its_style() {
    let cells = [
        stored(0, 0, styled_cell_v5(1, 0, &1234i32.to_be_bytes())),
        stored(1, 0, styled_cell_v5(1, 1, &34_352i32.to_be_bytes())),
        stored(2, 0, styled_cell_v5(2, 2, &number(-5))),
    ];
    let formats = [
        cell_format_record(1, 2, 3, true, false),
        cell_format_record(5, 0, 0, false, false),
        cell_format_record(4, 1, 2, false, true),
    ];
    let doc = parse(&styled_spreadsheet(&cells, &formats)).unwrap();
    let sheet = doc.main_spreadsheet().unwrap();
    let currency = sheet.cell(0, 0).unwrap().format;
    assert_eq!(currency.number, NumberFormat::Currency);
    assert_eq!((currency.digits, currency.thousands), (2, true));
    assert_eq!(currency.alignment, CellAlignment::Right);
    assert_eq!(
        sheet.cell(0, 1).unwrap().format.number,
        NumberFormat::Date(DateFormat::Numeric)
    );
    let fixed = sheet.cell(0, 2).unwrap().format;
    assert_eq!(
        (fixed.number, fixed.negative_in_parentheses),
        (NumberFormat::Fixed, true)
    );
    assert_eq!(sheet.cell(0, 2).unwrap().style, Some(2));
}

#[test]
fn csv_and_shown_text_apply_the_format() {
    let cells = [
        stored(0, 0, styled_cell_v5(1, 0, &1234i32.to_be_bytes())),
        stored(1, 0, styled_cell_v5(1, 1, &34_352i32.to_be_bytes())),
        stored(2, 0, styled_cell_v5(2, 2, &number(-5))),
        stored(3, 0, styled_cell_v5(1, 3, &7i32.to_be_bytes())),
    ];
    let formats = [
        cell_format_record(1, 2, 0, true, false),
        cell_format_record(5, 0, 0, false, false),
        cell_format_record(4, 1, 0, false, true),
        cell_format_record(2, 0, 0, false, false),
    ];
    let doc = parse(&styled_spreadsheet(&cells, &formats)).unwrap();
    let sheet = doc.main_spreadsheet().unwrap();
    let encoding = clarisworks::Encoding::MacRoman;
    assert_eq!(sheet.to_csv(encoding), "\"$1,234.00\",01/19/98,(5.0),700%\n");
    assert_eq!(sheet.to_text(encoding), "1234$\t01/19/1998\t-5\t700%");
}

#[test]
fn unknown_styles_and_general_cells_keep_the_general_format() {
    let cells = [stored(0, 0, styled_cell_v5(1, 9, &42i32.to_be_bytes()))];
    let doc = parse(&styled_spreadsheet(
        &cells,
        &[cell_format_record(2, 0, 0, false, false)],
    ))
    .unwrap();
    let cell = doc.main_spreadsheet().unwrap().cell(0, 0).unwrap();
    assert_eq!(cell.format.number, NumberFormat::General);
    assert_eq!(
        doc.main_spreadsheet()
            .unwrap()
            .to_csv(clarisworks::Encoding::MacRoman),
        "42\n"
    );
}

#[test]
fn generation_1_cells_carry_their_format_in_the_header() {
    // Kind 0 (16-bit integer) with format 2 (percent), flags: 2 digits, thousands.
    let percent = vec![0x02, 0x28, 0, 3];
    // Kind 0 with format 10 (12-hour time).
    let time = vec![0x0a, 0x00, 0, 0];
    let doc = parse(&spreadsheet_document(
        1,
        &[stored(0, 0, percent), stored(1, 0, time)],
    ))
    .unwrap();
    let sheet = doc.main_spreadsheet().unwrap();
    let format = sheet.cell(0, 0).unwrap().format;
    assert_eq!(
        (format.number, format.digits, format.thousands),
        (NumberFormat::Percent, 2, true)
    );
    assert_eq!(
        sheet.cell(0, 1).unwrap().format.number,
        NumberFormat::Time(TimeFormat::HourMinute12)
    );
}

#[test]
fn truncating_a_styled_sheet_never_panics() {
    let cells = [stored(0, 0, styled_cell_v5(1, 0, &1234i32.to_be_bytes()))];
    let file = styled_spreadsheet(&cells, &[cell_format_record(1, 2, 3, true, false)]);
    for len in 0..file.len() {
        let _ = parse(&file[..len]);
    }
}

#[test]
fn cells_take_the_font_of_their_style() {
    let cells = [stored(0, 0, styled_cell_v5(1, 0, &7i32.to_be_bytes()))];
    let doc = parse(&styled_spreadsheet(
        &cells,
        &[cell_format_record(0, 0, 0, false, false)],
    ))
    .unwrap();
    let font = doc
        .main_spreadsheet()
        .unwrap()
        .cell(0, 0)
        .unwrap()
        .font
        .expect("font");
    assert_eq!((font.font_id, font.size, font.face.bold()), (0, 10, true));
    assert_eq!(
        font.color,
        Some(clarisworks::Rgb {
            r: 0,
            g: 0x99,
            b: 0xff
        })
    );
}
