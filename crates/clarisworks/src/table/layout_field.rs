//! Field objects of database layouts: the graphics-zone records of type "database field"
//! name the field they show and the font (generations 1–3) or the style (generations 4–5)
//! its value prints in. Layout: `docs/format/database.md`.

use crate::byte_reader::ByteReader;
use crate::char_run::{parse_runs, CharRun};
use crate::table::cell_format::early_cell_format;
use crate::table::{CellAlignment, CellFormat};
use crate::{Generation, GraphicsZone, ObjectKind};
use serde::Serialize;

/// One field placed on a layout.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct LayoutField {
    /// File offset of the object's record (`GraphicObject::offset`).
    pub object_offset: usize,
    /// The field shown (index into `Database::fields`).
    pub field: u16,
    /// Generations 1–3: the format word before the field index (see `format`); 0 in
    /// generations 4–5.
    pub flags: u16,
    /// The font the value prints in, when stored or resolved from the style.
    pub font: Option<CharRun>,
    /// Generations 4–5: the style lookup id (format and font of the value).
    pub style_id: Option<i16>,
    /// How the value is shown: generations 1–3 store it in `flags` (high byte: alignment
    /// nibble 4 centre, 8 right, then the format code; low byte: digits and flags, as a
    /// v1–3 spreadsheet cell), generations 4–5 name a style's `CELL` record.
    pub format: Option<CellFormat>,
}

/// Where the type-specific bytes of a record start, and whether they hold a font (older
/// generations) or a style id; `None` where field records are not decoded.
fn tail_of(generation: Generation) -> Option<(usize, bool)> {
    match generation {
        Generation::ClarisWorks1 => Some((28, true)),
        Generation::ClarisWorks2To3 => Some((30, true)),
        Generation::ClarisWorks4 | Generation::ClarisWorks5 => Some((30, false)),
        Generation::AppleWorks6 => None,
    }
}

/// Every database field object of every graphics zone.
#[must_use]
pub fn read_layout_fields(
    reader: &ByteReader,
    zones: &[GraphicsZone],
    generation: Generation,
) -> Vec<LayoutField> {
    let Some((tail, with_font)) = tail_of(generation) else {
        return Vec::new();
    };
    zones
        .iter()
        .flat_map(|zone| &zone.objects)
        .filter(|object| object.kind == ObjectKind::DatabaseField)
        .filter_map(|object| {
            let at = object.offset.checked_add(tail)?;
            if with_font {
                let mut run = vec![0u8; 4];
                run.extend_from_slice(reader.slice(at + 4, 6)?);
                let flags = reader.u16_at(at)?;
                Some(LayoutField {
                    object_offset: object.offset,
                    field: reader.u16_at(at + 2)?,
                    flags,
                    font: parse_runs(&run, generation)?.first().copied(),
                    style_id: None,
                    format: Some(early_format(flags)),
                })
            } else {
                Some(LayoutField {
                    object_offset: object.offset,
                    field: reader.u16_at(at)?,
                    flags: 0,
                    font: None,
                    style_id: Some(reader.i16_at(at + 10)?),
                    format: None,
                })
            }
        })
        .collect()
}

/// The format a generation 1–3 field object stores in its flag word.
fn early_format(flags: u16) -> CellFormat {
    let [high, low] = flags.to_be_bytes();
    CellFormat {
        alignment: match high >> 4 {
            4 => CellAlignment::Center,
            8 => CellAlignment::Right,
            _ => CellAlignment::General,
        },
        ..early_cell_format(high, low)
    }
}

/// Gives generation 4–5 field objects the format and font their style names (style lookup
/// → definition → `CELL` and `CHAR` records, as spreadsheet cells).
pub fn resolve_layout_fields(fields: &mut [LayoutField], styles: &crate::style::Styles) {
    let pick = |list: &[CellFormat], id: i16| usize::try_from(id).ok().and_then(|i| list.get(i)).copied();
    for field in fields {
        if let Some(font) = field.font.as_mut() {
            crate::style::resolve_run_font(font, styles.fonts.len(), &styles.sheet);
        }
        let Some(style) = field.style_id.and_then(|id| styles.sheet.style(id)) else {
            continue;
        };
        field.format = pick(&styles.cell_formats, style.cell_format_id);
        field.font = styles.sheet.char_style_of(style).map(|c| c.font);
    }
}

#[cfg(test)]
mod tests {
    use super::early_format;
    use crate::table::{CellAlignment, NumberFormat};

    #[test]
    fn reads_alignment_format_digits_and_thousands_from_the_flag_word() {
        // Public `Clients Horizons d'Aventures` prints `$3,190` centred.
        let spent = early_format(0x4108);
        assert_eq!(
            (spent.number, spent.digits, spent.thousands),
            (NumberFormat::Currency, 0, true)
        );
        assert_eq!(spent.alignment, CellAlignment::Center);
        // Public `Sales Report` prints `$68.85` right-aligned.
        let total = early_format(0x8120);
        assert_eq!(
            (total.number, total.digits, total.alignment),
            (NumberFormat::Currency, 2, CellAlignment::Right)
        );
        assert_eq!(early_format(0x0020).alignment, CellAlignment::General);
    }

    #[test]
    fn appleworks_6_keeps_no_field_records_in_its_layouts() {
        use super::{read_layout_fields, tail_of};
        use crate::byte_reader::ByteReader;
        use crate::Generation;
        assert_eq!(tail_of(Generation::AppleWorks6), None);
        assert_eq!(tail_of(Generation::ClarisWorks1), Some((28, true)));
        let fields = read_layout_fields(&ByteReader::new(&[]), &[], Generation::AppleWorks6);
        assert_eq!(fields, vec![]);
    }
}
