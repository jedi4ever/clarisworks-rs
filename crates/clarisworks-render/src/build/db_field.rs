//! One database field object on a printed record (ADR 0044): its box (fill and border as
//! stored) and the record's value in the object's font, format and alignment; checkboxes
//! and pop-up menus as AppleWorks draws them (`db_widgets`); multimedia fields show their
//! record picture. Values print in the font `db_field_style` picks; lines below the box
//! print too, cut at its bottom (`db_value_text`).

use super::db_field_style::FieldFonts;
use super::db_pages::Band;
use super::db_value_text::clipped_text;
use super::db_widgets::{checkbox, popup};
use super::pictures::picture_item;
use super::run_style;
use super::shapes::{bounds_rect, shape_item};
use super::table_cells::{cell_paragraph, cell_style};
use super::table_grid::GridCell;
use crate::layout::TextMeasure;
use crate::model::{Rect, RenderItem};
use clarisworks::{
    CellAlignment, Database, Document, Encoding, FieldKind, ObjectKind, Picture, PlacedObject,
};

/// What every field box of one printed database shares.
pub struct FieldPrint<'a> {
    /// The text encoding of the document.
    pub encoding: Encoding,
    /// Text measurement.
    pub measure: &'a dyn TextMeasure,
    /// The fonts the values print in, in drawing order.
    pub fonts: FieldFonts,
}

/// A field box: its frame (fill and border as stored) and, in a body, the record's value.
pub fn field_items(
    doc: &Document,
    db: &Database,
    placed: &PlacedObject,
    band: &Band,
    records: &[usize],
    print: &FieldPrint,
) -> Vec<RenderItem> {
    let (encoding, measure) = (print.encoding, print.measure);
    let mut frame = placed.clone();
    frame.object.kind = ObjectKind::Rectangle;
    let mut items: Vec<RenderItem> = shape_item(doc, &frame).into_iter().collect();
    let field = db
        .layout_fields
        .iter()
        .find(|f| f.object_offset == placed.object.offset);
    let Some(field) = field else {
        return items;
    };
    // A summary part shows its summary fields over its group, other fields as its group's
    // first record holds them.
    let group = band.group.map(|(start, end)| &records[start..end]);
    let Some(record) = band.record.or_else(|| group.and_then(|g| g.first().copied())) else {
        return items;
    };
    let rect = bounds_rect(placed);
    let definition = db.fields.get(usize::from(field.field));
    let name = definition.map(|f| encoding.decode(&f.name)).unwrap_or_default();
    let summary = group.and_then(|g| {
        let records: Vec<usize> = g.to_vec();
        db.summary_value(usize::from(field.field), &records)
    });
    let text = match summary {
        Some(value) => db.printed_number(value, field, encoding),
        None => db.printed_value(record, field, encoding),
    };
    let kind = definition.map(|f| f.kind);
    let widget = matches!(
        kind,
        Some(FieldKind::Checkbox | FieldKind::PopupMenu | FieldKind::Multimedia)
    );
    let style = print
        .fonts
        .font(db, field, record, !widget && !text.is_empty())
        .map_or_else(|| cell_style(false), |font| run_style(doc, &font));
    match kind {
        Some(FieldKind::Checkbox) => {
            let checked = db.records[record]
                .get(usize::from(field.field))
                .and_then(|v| v.shown().number())
                .is_some_and(|n| n != 0.0);
            items.extend(checkbox(rect, &name, checked, style, measure));
            return items;
        }
        Some(FieldKind::PopupMenu) => {
            items.extend(popup(rect, &name, &text, style, measure));
            return items;
        }
        Some(FieldKind::Multimedia) => {
            let picture = db.record_picture(record, usize::from(field.field));
            items.extend(
                picture
                    .and_then(|i| doc.pictures.get(i))
                    .map(|p| fitted_picture(p, rect)),
            );
            return items;
        }
        _ => {}
    }
    if text.is_empty() {
        return items;
    }
    let align = match field.format.map_or(CellAlignment::General, |f| f.alignment) {
        CellAlignment::General => CellAlignment::Left,
        other => other,
    };
    let paragraphs: Vec<_> = text
        .split('\n')
        .map(|line| {
            cell_paragraph(&GridCell {
                text: line.to_string(),
                align,
                style: Some(style),
                ..GridCell::default()
            })
        })
        .collect();
    items.push(clipped_text(rect, &paragraphs, measure));
    items
}

/// A record picture in its field box: natural size (72 per inch), shrunk to fit with its
/// aspect ratio kept, from the box's top-left corner (our choice: no print shows one).
fn fitted_picture(picture: &Picture, rect: Rect) -> RenderItem {
    let side = |v: i32| f32::from(u16::try_from(v.max(1)).unwrap_or(u16::MAX));
    let (width, height) = (side(picture.width()), side(picture.height()));
    let scale = (rect.width / width).min(rect.height / height).min(1.0);
    let fitted = Rect {
        width: width * scale,
        height: height * scale,
        ..rect
    };
    picture_item(picture, fitted)
}
