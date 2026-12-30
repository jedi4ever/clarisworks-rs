//! Number format codes of a cell format: v4–6 and v1–3 (whose times come in another order).
//! Source: libmwaw `ClarisWksDbaseContent::readRecordSS`, `readRecordSSV1`.

use super::cell_format::{DateFormat, NumberFormat, TimeFormat};

/// A v4–6 format code (libmwaw `readRecordSS`).
#[must_use]
pub fn number_format_v4(code: u8) -> NumberFormat {
    match code {
        12 => NumberFormat::Time(TimeFormat::HourMinute24),
        13 => NumberFormat::Time(TimeFormat::HourMinuteSecond24),
        14 => NumberFormat::Time(TimeFormat::HourMinute12),
        15 => NumberFormat::Time(TimeFormat::HourMinuteSecond12),
        other => common_format(other),
    }
}

/// A v1–3 format code (libmwaw `readRecordSSV1`: the times come in another order).
#[must_use]
pub fn number_format_v1(code: u8) -> NumberFormat {
    match code {
        10 => NumberFormat::Time(TimeFormat::HourMinute12),
        11 => NumberFormat::Time(TimeFormat::HourMinuteSecond12),
        12 => NumberFormat::Time(TimeFormat::HourMinute24),
        13 => NumberFormat::Time(TimeFormat::HourMinuteSecond24),
        other => common_format(other),
    }
}

fn common_format(code: u8) -> NumberFormat {
    match code {
        0 => NumberFormat::General,
        1 => NumberFormat::Currency,
        2 => NumberFormat::Percent,
        3 => NumberFormat::Scientific,
        4 => NumberFormat::Fixed,
        5 => NumberFormat::Date(DateFormat::Numeric),
        6 => NumberFormat::Date(DateFormat::MonthNameShortYear),
        7 => NumberFormat::Date(DateFormat::MonthName),
        8 => NumberFormat::Date(DateFormat::AbbreviatedWeekday),
        9 => NumberFormat::Date(DateFormat::Weekday),
        other => NumberFormat::Other(other),
    }
}

#[cfg(test)]
mod tests {
    use super::{number_format_v1, number_format_v4, DateFormat, NumberFormat, TimeFormat};

    #[test]
    fn v4_and_v1_share_codes_up_to_nine_and_order_times_differently() {
        for code in 0..10 {
            assert_eq!(number_format_v4(code), number_format_v1(code));
        }
        assert_eq!(number_format_v4(5), NumberFormat::Date(DateFormat::Numeric));
        assert_eq!(number_format_v4(9), NumberFormat::Date(DateFormat::Weekday));
        let v4: Vec<_> = (12..16).map(number_format_v4).collect();
        let v1: Vec<_> = (10..14).map(number_format_v1).collect();
        let time = NumberFormat::Time;
        assert_eq!(
            v4,
            [
                time(TimeFormat::HourMinute24),
                time(TimeFormat::HourMinuteSecond24),
                time(TimeFormat::HourMinute12),
                time(TimeFormat::HourMinuteSecond12),
            ]
        );
        assert_eq!(
            v1,
            [
                time(TimeFormat::HourMinute12),
                time(TimeFormat::HourMinuteSecond12),
                time(TimeFormat::HourMinute24),
                time(TimeFormat::HourMinuteSecond24),
            ]
        );
        assert_eq!(number_format_v4(10), NumberFormat::Other(10));
        assert_eq!(number_format_v1(14), NumberFormat::Other(14));
    }
}
