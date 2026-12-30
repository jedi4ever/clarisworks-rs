//! The blocks after the field directory: per field, zero to two
//! length-prefixed blocks with its default text, its choices or its formula.
//! Source: libmwaw `ClarisWksDatabase::readDefaults` (block counts per kind).

use crate::byte_reader::ByteReader;
use crate::table::field::{DatabaseField, FieldKind};
use crate::table::formula::{parse_formula, FormulaContext};

/// How many blocks a field owns; `None` for a kind whose count is unknown.
fn block_count(field: &DatabaseField, generation_byte: u8) -> Option<usize> {
    Some(match field.kind {
        FieldKind::Text if generation_byte >= 4 || field.default_kind == 8 => 1,
        FieldKind::Text | FieldKind::Number | FieldKind::Date | FieldKind::Time | FieldKind::Multimedia => 0,
        FieldKind::ValueList if generation_byte >= 3 => 2,
        FieldKind::Calculation | FieldKind::Summary | FieldKind::Checkbox | FieldKind::ValueList => 1,
        FieldKind::PopupMenu | FieldKind::RadioButtons => 2,
        FieldKind::Unknown(_) => return None,
    })
}

/// Fills formulas and choices from the blocks at `offset`. Stops at the
/// first block that does not validate; fields read so far keep their data.
pub fn read_field_defaults(
    reader: &ByteReader,
    offset: usize,
    fields: &mut [DatabaseField],
    generation_byte: u8,
) {
    let mut next = offset;
    for (index, field) in fields.iter_mut().enumerate() {
        let Some(count) = block_count(field, generation_byte) else {
            return;
        };
        for block in 0..count {
            match read_block(reader, next, field, block, count, index, generation_byte) {
                Some(after) => next = after,
                None => return,
            }
        }
    }
}

fn read_block(
    reader: &ByteReader,
    at: usize,
    field: &mut DatabaseField,
    block: usize,
    count: usize,
    index: usize,
    generation_byte: u8,
) -> Option<usize> {
    let size = reader.u32_at(at)? as usize;
    let body = reader.slice(at + 4, size)?;
    let end = at + 4 + size;
    if generation_byte <= 2 && field.kind == FieldKind::Text {
        return Some(end); // the whole block is the default text
    }
    let first_len = usize::from(*body.first()?);
    if field.kind.is_computed() {
        let tokens = body.get(1..).filter(|t| t.len() == first_len)?;
        field.formula_tokens = tokens.to_vec();
        let context = FormulaContext {
            row: 0,
            column: u32::try_from(index).ok()?,
            wide_references: generation_byte >= 6,
        };
        field.formula = parse_formula(tokens, context);
        return Some(end);
    }
    let is_list = if field.kind == FieldKind::ValueList {
        block == 1
    } else {
        block == 0 && count == 2
    };
    if is_list {
        field.choices = pascal_strings(body)?;
    } else if generation_byte > 2 && first_len + 1 != size {
        return None;
    }
    Some(end)
}

/// Back-to-back Pascal strings filling `body` exactly.
fn pascal_strings(body: &[u8]) -> Option<Vec<Vec<u8>>> {
    let mut strings = Vec::new();
    let mut at = 0;
    while at < body.len() {
        let len = usize::from(body[at]);
        strings.push(body.get(at + 1..at + 1 + len)?.to_vec());
        at += 1 + len;
    }
    Some(strings)
}

#[cfg(test)]
mod tests {
    use super::{pascal_strings, read_field_defaults};
    use crate::byte_reader::ByteReader;
    use crate::table::field::{DatabaseField, FieldKind};

    #[test]
    fn a_field_of_unknown_kind_ends_the_blocks() {
        let field = |kind| DatabaseField {
            name: b"f".to_vec(),
            kind,
            result_kind: 0,
            default_kind: 0,
            formula_tokens: Vec::new(),
            formula: None,
            formula_text: None,
            choices: Vec::new(),
        };
        let mut fields = vec![field(FieldKind::Unknown(99)), field(FieldKind::PopupMenu)];
        let blocks = b"\0\0\0\x04\x03Red\0\0\0\x04\x03Red";
        read_field_defaults(&ByteReader::new(blocks), 0, &mut fields, 5);
        assert!(fields[1].choices.is_empty(), "the blocks after it are not read");
    }

    #[test]
    fn splits_choices_and_rejects_an_overlong_string() {
        assert_eq!(
            pascal_strings(b"\x03Red\x04Blue"),
            Some(vec![b"Red".to_vec(), b"Blue".to_vec()])
        );
        assert_eq!(pascal_strings(b"\x05Red"), None);
    }
}
