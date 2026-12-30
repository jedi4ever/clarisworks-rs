//! The database field directory: a list zone right after the database
//! `DSET` zone, one fixed-size record per field.
//! Layout: `docs/format/tables.md#database-fields`.

use crate::byte_reader::ByteReader;
use crate::table::formula::Expr;
use crate::table::list_zone::parse_list_zone;
use serde::Serialize;

/// What a field holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum FieldKind {
    /// Text.
    Text,
    /// A number.
    Number,
    /// Days since 1904-01-01.
    Date,
    /// Seconds since midnight.
    Time,
    /// A calculation (see `DatabaseField::formula`).
    Calculation,
    /// A summary over records.
    Summary,
    /// A pop-up menu.
    PopupMenu,
    /// A checkbox.
    Checkbox,
    /// Radio buttons.
    RadioButtons,
    /// A picture or movie.
    Multimedia,
    /// Text restricted to a list of values.
    ValueList,
    /// A kind byte with no known meaning.
    Unknown(u8),
}

impl FieldKind {
    /// The kind byte at +64; its meaning changed after ClarisWorks 2.
    fn from_byte(byte: u8, generation_byte: u8) -> FieldKind {
        let early = generation_byte <= 2;
        match byte {
            0 => FieldKind::Text,
            1 => FieldKind::Number,
            2 => FieldKind::Date,
            3 => FieldKind::Time,
            4 if early => FieldKind::Calculation,
            4 => FieldKind::PopupMenu,
            5 if early => FieldKind::Summary,
            5 => FieldKind::Checkbox,
            6 => FieldKind::RadioButtons,
            7 if generation_byte == 4 => FieldKind::Calculation,
            7 => FieldKind::Multimedia,
            8 if generation_byte == 4 => FieldKind::Summary,
            10 => FieldKind::Calculation,
            11 => FieldKind::Summary,
            other => FieldKind::Unknown(other),
        }
    }

    /// Calculation and summary fields store a formula and a computed result.
    #[must_use]
    pub fn is_computed(self) -> bool {
        matches!(self, FieldKind::Calculation | FieldKind::Summary)
    }
}

/// One database field.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DatabaseField {
    /// The field name in the document's encoding.
    pub name: Vec<u8>,
    /// What the field holds.
    pub kind: FieldKind,
    /// What a calculation produces (byte +70): 1 number, 2 date, 3 time, else text.
    pub result_kind: u8,
    /// The byte at +121 (generation 2 and later) that tells whether a text field has a default.
    #[serde(skip)]
    pub default_kind: u8,
    /// Calculation or summary formula tokens, and their decoding.
    pub formula_tokens: Vec<u8>,
    /// The decoded formula, when every token is understood.
    pub formula: Option<Expr>,
    /// The formula as ClarisWorks shows it, with field names.
    pub formula_text: Option<String>,
    /// Pop-up menu, radio button and value-list choices.
    pub choices: Vec<Vec<u8>>,
}

const NAME_MAX: usize = 63;
const KIND_AT: usize = 64;
const RESULT_KIND_AT: usize = 70;
const SUBTYPE_AT: usize = 117;
const DEFAULT_KIND_AT: usize = 121;
const VALUE_LIST_FLAG: u16 = 0x80;
/// Record sizes OFV accepts; the corpus has 118 (v1), 168 (v2) and 172 (v5).
const RECORD_SIZES: std::ops::RangeInclusive<usize> = 118..=512;

/// Reads the field directory at `offset`; returns the fields and the offset after it.
pub fn parse_field_directory(
    reader: &ByteReader,
    offset: usize,
    generation_byte: u8,
) -> Option<(Vec<DatabaseField>, usize)> {
    let zone = parse_list_zone(reader, offset)?;
    if zone.count == 0 || !RECORD_SIZES.contains(&zone.entry_size) {
        return None;
    }
    let fields = (0..zone.count)
        .map(|index| parse_field(reader, zone.entries + index * zone.entry_size, generation_byte))
        .collect::<Option<Vec<_>>>()?;
    Some((fields, zone.end))
}

fn parse_field(reader: &ByteReader, at: usize, generation_byte: u8) -> Option<DatabaseField> {
    let name_len = usize::from(reader.u8_at(at)?);
    if name_len > NAME_MAX {
        return None;
    }
    let mut kind = FieldKind::from_byte(reader.u8_at(at + KIND_AT)?, generation_byte);
    let later = generation_byte > 1;
    if later && kind == FieldKind::Text && reader.u16_at(at + SUBTYPE_AT)? & VALUE_LIST_FLAG != 0 {
        kind = FieldKind::ValueList;
    }
    Some(DatabaseField {
        name: reader.slice(at + 1, name_len)?.to_vec(),
        kind,
        result_kind: reader.u8_at(at + RESULT_KIND_AT)?,
        default_kind: if later {
            reader.u8_at(at + DEFAULT_KIND_AT)?
        } else {
            0
        },
        formula_tokens: Vec::new(),
        formula: None,
        formula_text: None,
        choices: Vec::new(),
    })
}

#[cfg(test)]
#[path = "field_test.rs"]
mod tests;
