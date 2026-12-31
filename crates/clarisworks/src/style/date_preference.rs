//! The document's date format: ClarisWorks's Preferences > Text > Date Format, which every
//! date field of the document prints in (`docs/format/page-setup.md`, "Date format").
//!
//! One byte in the fixed header area before the print record: offset 296 in generation 5
//! files, 348 in AppleWorks 6; 0–4 name the five formats in the order of the cell date
//! formats (numeric, short month, long month, short weekday, long weekday). Found by corpus
//! experiment against AppleWorks's prints: the byte matches the printed date in all 36 public
//! generation 5 prints with a date field and in 80 of 82 private AppleWorks 6 prints (the
//! other two print a long date next to a typed one). Other generations: not seen.

use crate::byte_reader::ByteReader;
use crate::table::DateFormat;
use crate::Generation;

/// The date format the document's date fields print in; `None` when the generation's byte
/// is not known or holds another value.
pub(super) fn date_format(reader: &ByteReader, generation: Generation) -> Option<DateFormat> {
    let at = match generation {
        Generation::ClarisWorks5 => 296,
        Generation::AppleWorks6 => 348,
        _ => return None,
    };
    Some(match reader.u8_at(at)? {
        0 => DateFormat::Numeric,
        1 => DateFormat::MonthNameShortYear,
        2 => DateFormat::MonthName,
        3 => DateFormat::AbbreviatedWeekday,
        4 => DateFormat::Weekday,
        _ => return None,
    })
}
