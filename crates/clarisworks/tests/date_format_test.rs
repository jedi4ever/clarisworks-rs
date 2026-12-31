//! The document's date format (Preferences > Text > Date Format), which date fields print in:
//! one byte in the header area (`docs/format/page-setup.md`, "Date format").

mod support;

use clarisworks::{parse, DateFormat};
use support::styles::{document_start, PageSpec};
use support::{text_frame, TextFrameSpec};

fn with_date_byte(generation: u8, at: usize, value: u8) -> Vec<u8> {
    let mut bytes = document_start(&PageSpec::letter(generation));
    bytes[at] = value;
    bytes.extend_from_slice(&text_frame(&TextFrameSpec::main(generation, vec![b"Date\0"])));
    bytes
}

#[test]
fn reads_the_five_date_formats_in_generations_5_and_6() {
    let formats = [
        DateFormat::Numeric,
        DateFormat::MonthNameShortYear,
        DateFormat::MonthName,
        DateFormat::AbbreviatedWeekday,
        DateFormat::Weekday,
    ];
    for (generation, at) in [(5u8, 296usize), (6, 348)] {
        for (value, format) in (0u8..).zip(formats) {
            let page = parse(&with_date_byte(generation, at, value))
                .unwrap()
                .page
                .unwrap();
            assert_eq!(page.date_format, Some(format), "v{generation} byte {value}");
        }
    }
}

#[test]
fn an_unknown_value_or_another_generation_has_no_date_format() {
    let page = parse(&with_date_byte(5, 296, 9)).unwrap().page.unwrap();
    assert_eq!(page.date_format, None);
    let page = parse(&with_date_byte(4, 296, 2)).unwrap().page.unwrap();
    assert_eq!(page.date_format, None);
}
