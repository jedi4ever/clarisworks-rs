//! The `KSEN` list of the AppleWorks 6 style zone: 14-byte records a style definition names at
//! +26 (v6 only). libmwaw uses them for the borders and vertical alignment of AppleWorks 6
//! table cells (`ClarisWksStyleManager::readKSEN`, `ClarisWksTable`).
//!
//! | Offset | Field |
//! |---|---|
//! | 0 | i16, always -1 |
//! | 2 | i32, a count (not decoded) |
//! | 6, 8 | two flag words (0 or 0xf in the corpus) |
//! | 10 | line kind: 0 plain, 1 dashed, 2 dotted, 3 double, 4 double (thick outside), 5 double (thick inside) |
//! | 11 | vertical alignment |
//! | 12 | line count |
//! | 13 | not decoded |
//!
//! Corpus: 55 public AppleWorks 6 files have the list; every record has line kind,
//! alignment and line count 0 (no table uses them), so nothing renders from it yet.

use crate::byte_reader::ByteReader;
use serde::Serialize;

/// The line kind byte (+10).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub enum KsenLine {
    /// 0: one plain line.
    #[default]
    Plain,
    /// 1: dashes.
    Dashed,
    /// 2: dots.
    Dotted,
    /// 3: two lines.
    Double,
    /// 4: two lines, the outer one thicker.
    DoubleThickOutside,
    /// 5: two lines, the inner one thicker.
    DoubleThickInside,
}

/// One `KSEN` record.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct Ksen {
    /// The line kind.
    pub line: KsenLine,
    /// Vertical alignment byte (+11; values not seen in any file).
    pub vertical_align: u8,
    /// Line count byte (+12).
    pub lines: u8,
}

/// Shortest record read.
const KSEN_RECORD: usize = 14;

/// One record; `None` when short or the line kind is unknown.
#[must_use]
pub fn parse_ksen(record: &[u8]) -> Option<Ksen> {
    if record.len() < KSEN_RECORD {
        return None;
    }
    let r = ByteReader::new(record);
    let line = match r.u8_at(10)? {
        0 => KsenLine::Plain,
        1 => KsenLine::Dashed,
        2 => KsenLine::Dotted,
        3 => KsenLine::Double,
        4 => KsenLine::DoubleThickOutside,
        5 => KsenLine::DoubleThickInside,
        _ => return None,
    };
    Some(Ksen {
        line,
        vertical_align: r.u8_at(11)?,
        lines: r.u8_at(12)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_line_kind_alignment_and_lines() {
        let mut record = vec![0xff, 0xff, 0, 0, 0, 1, 0, 0xf, 0, 0, 3, 1, 2, 0];
        let ksen = parse_ksen(&record).expect("record");
        assert_eq!(
            (ksen.line, ksen.vertical_align, ksen.lines),
            (KsenLine::Double, 1, 2)
        );
        let lines = [
            KsenLine::Plain,
            KsenLine::Dashed,
            KsenLine::Dotted,
            KsenLine::Double,
            KsenLine::DoubleThickOutside,
            KsenLine::DoubleThickInside,
        ];
        for (code, line) in (0u8..).zip(lines) {
            record[10] = code;
            assert_eq!(parse_ksen(&record).unwrap().line, line);
        }
        record[10] = 9;
        assert!(parse_ksen(&record).is_none());
        for len in 0..KSEN_RECORD {
            assert!(parse_ksen(&record[..len]).is_none());
        }
    }
}
