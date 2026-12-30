use super::{libmwaw_text_number, shown_general, shown_general_in, shown_number};
use crate::table::cell_format::{CellFormat, DateFormat, NumberFormat, TimeFormat};

fn format(number: NumberFormat, digits: u8) -> CellFormat {
    CellFormat {
        number,
        digits,
        ..CellFormat::default()
    }
}

#[test]
fn currency_percent_fixed_and_scientific() {
    let mut currency = format(NumberFormat::Currency, 2);
    currency.thousands = true;
    assert_eq!(shown_number(1_234_567.891, currency).unwrap(), "$1,234,567.89");
    assert_eq!(shown_number(-12.5, currency).unwrap(), "-$12.50");
    currency.negative_in_parentheses = true;
    assert_eq!(shown_number(-12.5, currency).unwrap(), "($12.50)");
    assert_eq!(
        shown_number(0.425_296, format(NumberFormat::Percent, 2)).unwrap(),
        "42.53%"
    );
    assert_eq!(
        shown_number(1.23456, format(NumberFormat::Fixed, 3)).unwrap(),
        "1.235"
    );
    assert_eq!(
        shown_number(1234.5, format(NumberFormat::Scientific, 2)).unwrap(),
        "1.23e+03"
    );
    assert_eq!(
        shown_number(0.00012, format(NumberFormat::Scientific, 1)).unwrap(),
        "1.2e-04"
    );
    assert_eq!(shown_number(5.0, format(NumberFormat::General, 2)), None);
}

#[test]
fn the_five_date_formats() {
    let day = 34_352.0; // 1998-01-19, a Monday
    let shown = |d| shown_number(day, format(NumberFormat::Date(d), 0)).unwrap();
    assert_eq!(shown(DateFormat::Numeric), "01/19/98");
    assert_eq!(shown(DateFormat::MonthNameShortYear), "January 19, 98");
    assert_eq!(shown(DateFormat::MonthName), "January 19, 1998");
    assert_eq!(shown(DateFormat::AbbreviatedWeekday), "Mon, Jan 19 98");
    assert_eq!(shown(DateFormat::Weekday), "Monday, January 19 1998");
}

#[test]
fn the_four_time_formats() {
    let time = 0.6875 + 10.0; // 16:30:00, any day
    let shown = |t| shown_number(time, format(NumberFormat::Time(t), 0)).unwrap();
    assert_eq!(shown(TimeFormat::HourMinute12), "04:30 PM");
    assert_eq!(shown(TimeFormat::HourMinuteSecond12), "04:30:00 PM");
    assert_eq!(shown(TimeFormat::HourMinute24), "16:30");
    assert_eq!(shown(TimeFormat::HourMinuteSecond24), "16:30:00");
}

#[test]
fn libmwaw_text_writes_g_with_suffixes() {
    assert_eq!(
        libmwaw_text_number(165_356.0, format(NumberFormat::Currency, 2)).unwrap(),
        "165356$"
    );
    assert_eq!(
        libmwaw_text_number(0.671_985, format(NumberFormat::Percent, 2)).unwrap(),
        "67.1985%"
    );
    let date = format(NumberFormat::Date(DateFormat::Numeric), 0);
    assert_eq!(libmwaw_text_number(34_352.0, date).unwrap(), "01/19/1998");
    assert_eq!(libmwaw_text_number(2.5, format(NumberFormat::Fixed, 2)), None);
}

#[test]
fn general_numbers_show_whole_numbers_in_full() {
    assert_eq!(shown_general(1_214_950.0), "1214950");
    assert_eq!(shown_general(-42.0), "-42");
    assert_eq!(shown_general(0.117_457_816_794_304), "0.1174578168");
    assert_eq!(shown_general(1234.5), "1234.5");
    assert_eq!(shown_general(0.1 + 0.2), "0.3");
}

#[test]
fn general_numbers_take_thousands_separators_when_the_format_asks() {
    let mut general = format(NumberFormat::General, 2);
    assert_eq!(shown_general_in(3350.0, general), "3350");
    general.thousands = true;
    assert_eq!(shown_general_in(3350.0, general), "3,350");
    assert_eq!(shown_general_in(-1_234_567.25, general), "-1,234,567.25");
    assert_eq!(shown_general_in(83.0, general), "83");
    assert_eq!(shown_general_in(1e20, general), shown_general(1e20));
}

#[test]
fn general_numbers_of_ten_digits_and_more_show_no_decimals() {
    assert_eq!(shown_general(1_234_567_890.75), "1234567891");
    assert_eq!(shown_general(12.5), "12.5");
}
