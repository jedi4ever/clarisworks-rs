use super::*;

fn format(number: NumberFormat) -> CellFormat {
    CellFormat {
        number,
        ..CellFormat::default()
    }
}

#[test]
fn number_formats_map_to_excel_codes() {
    assert_eq!(number_format(&format(NumberFormat::General)), None);
    assert_eq!(number_format(&format(NumberFormat::Other(10))), None);
    assert_eq!(
        number_format(&format(NumberFormat::Currency)).unwrap(),
        "$#,##0.00"
    );
    let mut percent = format(NumberFormat::Percent);
    percent.digits = 0;
    percent.negative_in_parentheses = true;
    assert_eq!(number_format(&percent).unwrap(), "0%;(0%)");
    assert_eq!(
        number_format(&format(NumberFormat::Scientific)).unwrap(),
        "0.00E+00"
    );
    let mut fixed = format(NumberFormat::Fixed);
    fixed.thousands = true;
    fixed.digits = 1;
    assert_eq!(number_format(&fixed).unwrap(), "#,##0.0");
    let dates = [
        (DateFormat::Numeric, "mm/dd/yy"),
        (DateFormat::MonthNameShortYear, "mmmm d, yy"),
        (DateFormat::MonthName, "mmmm d, yyyy"),
        (DateFormat::AbbreviatedWeekday, "ddd, mmm d yy"),
        (DateFormat::Weekday, "dddd, mmmm d yyyy"),
    ];
    for (date, code) in dates {
        assert_eq!(number_format(&format(NumberFormat::Date(date))).unwrap(), code);
        assert!(is_date(&format(NumberFormat::Date(date))));
    }
    let times = [
        (TimeFormat::HourMinute12, "hh:mm AM/PM"),
        (TimeFormat::HourMinuteSecond12, "hh:mm:ss AM/PM"),
        (TimeFormat::HourMinute24, "hh:mm"),
        (TimeFormat::HourMinuteSecond24, "hh:mm:ss"),
    ];
    for (time, code) in times {
        assert_eq!(number_format(&format(NumberFormat::Time(time))).unwrap(), code);
        assert!(!is_date(&format(NumberFormat::Time(time))));
    }
}
