//! One database field object on a printed record (ADR 0044): its box (fill and border as
//! stored) and the record's value in the object's font, format and alignment; checkboxes
//! and pop-up menus as AppleWorks draws them (`db_widgets`).

use super::db_pages::Band;
use super::db_widgets::{checkbox, popup};
use super::run_style;
use super::shapes::{bounds_rect, shape_item};
use super::table_cells::{cell_paragraph, cell_style};
use super::table_grid::GridCell;
use crate::layout::{lay_out_block, TextMeasure};
use crate::model::RenderItem;
use clarisworks::{CellAlignment, Database, Document, Encoding, FieldKind, ObjectKind, PlacedObject};

/// A field box: its frame (fill and border as stored) and, in a body, the record's value.
pub fn field_items(
    doc: &Document,
    db: &Database,
    placed: &PlacedObject,
    band: &Band,
    records: &[usize],
    encoding: Encoding,
    measure: &dyn TextMeasure,
) -> Vec<RenderItem> {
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
    let style = field
        .font
        .as_ref()
        .map_or_else(|| cell_style(false), |font| run_style(doc, font));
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
    match definition.map(|f| f.kind) {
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
    items.push(RenderItem::TextBlock(lay_out_block(rect, &paragraphs, measure)));
    items
}
