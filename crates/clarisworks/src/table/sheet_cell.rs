//! One spreadsheet cell's stored bytes. Generations 1–3 start with a kind
//! nibble and flags; generations 4–6 with a size word, kind, format and
//! style. Layout: `docs/format/tables.md#spreadsheet-cells`.

use crate::byte_reader::ByteReader;
use crate::table::cell_format::{early_cell_format, CellFormat};
use crate::table::cell_table::CellSlot;
use crate::table::formula::{parse_formula, FormulaContext};
use crate::table::formula_text::formula_text;
use crate::table::value::{extended_number, integer_number, Cell, CellValue};
use crate::Encoding;

const KIND_FORMULA: u8 = 4;
/// Generation 1–3 flag: six style bytes follow the two-byte header.
const HAS_STYLE: u8 = 0x01;

/// Decodes the cell in `slot`; `None` when its header does not validate.
pub fn parse_sheet_cell(reader: &ByteReader, slot: &CellSlot, generation_byte: u8) -> Option<Cell> {
    let bytes = reader.slice(slot.offset, slot.limit.checked_sub(slot.offset)?)?;
    let context = FormulaContext {
        row: slot.row,
        column: slot.column,
        wide_references: generation_byte >= 6,
    };
    let (value, style, format) = if generation_byte >= 4 {
        let style = i16::from_be_bytes([*bytes.get(4)?, *bytes.get(5)?]);
        (sized_cell(bytes, context)?, Some(style), CellFormat::default())
    } else {
        let format = early_cell_format(*bytes.first()?, *bytes.get(1)?);
        (early_cell(bytes, context)?, None, format)
    };
    Some(Cell {
        row: slot.row,
        column: slot.column,
        value,
        offset: slot.offset,
        style,
        format,
        font: None,
    })
}

/// Generations 4–6: size u16, kind u8, format u8, style i16, value.
fn sized_cell(bytes: &[u8], context: FormulaContext) -> Option<CellValue> {
    let size = usize::from(u16::from_be_bytes([*bytes.first()?, *bytes.get(1)?]));
    let cell = bytes.get(..size.checked_add(2)?)?;
    if size < 4 {
        return None;
    }
    let kind = cell[2];
    let body = &cell[6..];
    if kind != KIND_FORMULA {
        return Some(value_of(kind, body, cell));
    }
    // Formula: result kind, a flag byte, token count, tokens, one byte, result.
    let (result_kind, token_len) = (*body.first()?, usize::from(*body.get(2)?));
    let tokens = body.get(3..3 + token_len)?;
    let cached = body
        .get(4 + token_len..)
        .map(|rest| value_of(result_kind, rest, rest));
    Some(formula(tokens, cached, context))
}

/// Generations 1–3: kind << 4 | format, flags, optional style, value.
fn early_cell(bytes: &[u8], context: FormulaContext) -> Option<CellValue> {
    // Flags: 0x01 style bytes follow, 0x02 locked, 0x04 negative in parentheses,
    // 0x08 thousands separators, high nibble = decimal digits.
    let (head, flags) = (*bytes.first()?, *bytes.get(1)?);
    let kind = head >> 4;
    let body = bytes.get(if flags & HAS_STYLE != 0 { 8 } else { 2 }..)?;
    if kind != KIND_FORMULA {
        return Some(value_of(kind, body, bytes.get(..2)?));
    }
    // Formula: token count, tokens, padding to an even length, result header, result.
    let token_len = usize::from(*body.first()?);
    let tokens = body.get(1..1 + token_len)?;
    let result_at = (1 + token_len).next_multiple_of(2);
    let cached = body
        .get(result_at..result_at + 2)
        .map(|header| value_of(header[0] >> 4, &body[result_at + 2..], header));
    Some(formula(tokens, cached, context))
}

fn formula(tokens: &[u8], cached: Option<CellValue>, context: FormulaContext) -> CellValue {
    let expr = parse_formula(tokens, context);
    let text = expr
        .as_ref()
        .map(|expr| formula_text(expr, Encoding::MacRoman, &|index| format!("'field {index}'")));
    CellValue::Formula {
        tokens: tokens.to_vec(),
        expr,
        text,
        cached: cached.map(Box::new),
    }
}

/// A value of `kind` stored in `body`; `whole` is kept for kinds not decoded.
fn value_of(kind: u8, body: &[u8], whole: &[u8]) -> CellValue {
    let decoded = match kind {
        0 => body.get(..2).and_then(integer_number),
        1 => body.get(..4).and_then(integer_number),
        2 => extended_number(body),
        3 => body
            .first()
            .and_then(|len| body.get(1..1 + usize::from(*len)))
            .map(|t| CellValue::Text(t.to_vec())),
        5 => body.first().map(|b| CellValue::Boolean(*b != 0)),
        6 => body.first().map(|b| CellValue::Error(*b)),
        7..=9 => Some(CellValue::Blank),
        _ => None,
    };
    decoded.unwrap_or_else(|| CellValue::Unknown {
        kind,
        raw: whole.to_vec(),
    })
}

#[cfg(test)]
mod tests {
    use super::{parse_sheet_cell, ByteReader, CellSlot, CellValue};

    fn value(bytes: &[u8], generation: u8) -> Option<CellValue> {
        let slot = CellSlot {
            column: 0,
            row: 0,
            offset: 0,
            limit: bytes.len(),
        };
        parse_sheet_cell(&ByteReader::new(bytes), &slot, generation).map(|cell| cell.value)
    }

    #[test]
    fn a_sized_cell_needs_its_four_header_bytes() {
        assert_eq!(value(&[0, 2, 0, 0, 0, 0], 5), None);
    }

    #[test]
    fn kinds_past_nine_keep_their_bytes() {
        let bytes = [0, 4, 10, 0, 0, 0];
        assert_eq!(
            value(&bytes, 5),
            Some(CellValue::Unknown {
                kind: 10,
                raw: bytes.to_vec()
            })
        );
        // Kinds 7 to 9 are blank cells.
        assert_eq!(value(&[0, 4, 8, 0, 0, 0], 5), Some(CellValue::Blank));
    }
}
