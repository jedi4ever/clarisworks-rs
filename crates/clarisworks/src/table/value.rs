//! Cell values shared by spreadsheets and database records.

use crate::table::formula::Expr;
use serde::Serialize;

/// What one stored cell holds.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub enum CellValue {
    /// A number; `raw` keeps the stored bytes (2- or 4-byte integer, or the
    /// ten bytes of an 80-bit extended number).
    Number {
        /// The number.
        value: f64,
        /// The stored bytes.
        raw: Vec<u8>,
    },
    /// Text in the document's (unstored) encoding.
    Text(Vec<u8>),
    /// A logical value.
    Boolean(bool),
    /// An error result (`#ERROR!`, `#N/A`); the stored code byte.
    Error(u8),
    /// A formula: its token bytes, the decoded expression and its text when
    /// every token is understood, and the result saved with the file.
    Formula {
        /// The stored formula tokens.
        tokens: Vec<u8>,
        /// The decoded expression, when every token is understood.
        expr: Option<Expr>,
        /// The formula as ClarisWorks shows it, e.g. `=A1+B2` (Mac Roman literals).
        text: Option<String>,
        /// The result saved with the file.
        cached: Option<Box<CellValue>>,
    },
    /// A stored cell without a value (formatting only, or text overflow from a neighbour).
    Blank,
    /// A cell kind this parser does not decode; the cell's stored bytes.
    Unknown {
        /// The stored cell kind.
        kind: u8,
        /// The cell's stored bytes.
        raw: Vec<u8>,
    },
}

impl CellValue {
    /// The number this cell shows: its own, or a formula's saved result.
    #[must_use]
    pub fn number(&self) -> Option<f64> {
        match self {
            CellValue::Number { value, .. } => Some(*value),
            CellValue::Formula { cached, .. } => cached.as_deref().and_then(CellValue::number),
            _ => None,
        }
    }

    /// The value the file shows: a formula's saved result, else the value itself.
    #[must_use]
    pub fn shown(&self) -> &CellValue {
        match self {
            CellValue::Formula {
                cached: Some(cached), ..
            } => cached.shown(),
            other => other,
        }
    }
}

/// One spreadsheet cell; rows and columns count from 0 (A1 is row 0, column 0).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Cell {
    /// Zero-based row.
    pub row: u32,
    /// Zero-based column.
    pub column: u32,
    /// What the cell holds.
    pub value: CellValue,
    /// File offset of the cell's stored bytes.
    pub offset: usize,
    /// Style lookup id (generations 4–6; formats, fonts and `Document::cell_fill` resolve it).
    pub style: Option<i16>,
    /// How the cell shows its number (resolved through `style` in v4–6).
    pub format: super::cell_format::CellFormat,
    /// The font of a v4–6 cell's style (font id, face, size, colour), when it has one.
    pub font: Option<crate::CharRun>,
}

/// Builds a number from stored integer bytes (big-endian, signed).
pub fn integer_number(raw: &[u8]) -> Option<CellValue> {
    let value = match raw.len() {
        1 => f64::from(i8::from_be_bytes([raw[0]])),
        2 => f64::from(i16::from_be_bytes([raw[0], raw[1]])),
        4 => f64::from(i32::from_be_bytes([raw[0], raw[1], raw[2], raw[3]])),
        _ => return None,
    };
    Some(CellValue::Number {
        value,
        raw: raw.to_vec(),
    })
}

/// Builds a number from ten stored extended bytes; `None` if they are not a finite number.
pub fn extended_number(raw: &[u8]) -> Option<CellValue> {
    let raw = raw.get(..super::extended::EXTENDED_LEN)?;
    Some(CellValue::Number {
        value: super::extended::extended_to_f64(raw)?,
        raw: raw.to_vec(),
    })
}

#[cfg(test)]
mod tests {
    use super::{integer_number, CellValue};

    #[test]
    fn integers_are_one_two_or_four_signed_bytes() {
        let value = |raw: &[u8]| integer_number(raw).and_then(|v| v.number());
        assert_eq!(value(&[0xff]), Some(-1.0));
        assert_eq!(value(&[0x80, 0]), Some(-32_768.0));
        assert_eq!(value(&[0, 1, 0, 0]), Some(65_536.0));
        assert_eq!(integer_number(&[0, 0, 1]), None);
        assert!(matches!(integer_number(&[7]), Some(CellValue::Number { raw, .. }) if raw == [7]));
    }
}
