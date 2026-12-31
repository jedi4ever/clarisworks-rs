//! A database printed in its current layout (ADR 0044): the layout's objects placed per part
//! by `db_pages`, each field box filled with the record's value in its font and format.

use super::db_clip::{can_cut, cut};
use super::db_field::{field_items, FieldPrint};
use super::db_field_style::FieldFonts;
use super::db_page_clip::clip_to_area;
use super::db_pages::{layout_area, layout_bands};
use super::db_running::{database_running_rects, records_area};
use super::frame_items::{render_item, ItemContext};
use super::hooks::PageGeometry;
use super::page_setup::imageable_area;
use super::picture_text::picture_text_item;
use super::shapes::{bounds_rect, shape_item};
use super::{PageNumbers, PlacedItem};
use crate::layout::TextMeasure;
use crate::model::RenderItem;
use crate::style::Rgb;
use clarisworks::{Database, DatabaseLayout, Document, DocumentKind, Encoding, ObjectKind, PlacedObject};
use std::collections::BTreeMap;

/// The document's own database and the layout it prints in, when the document is a
/// database whose layouts were decoded (the saved current layout, else the first).
#[must_use]
pub fn printed_layout(doc: &Document) -> Option<(&Database, &DatabaseLayout)> {
    if doc.header.kind != DocumentKind::Database {
        return None;
    }
    let db = doc.main_database()?;
    let layout = db.layouts.get(db.current_layout.unwrap_or(0))?;
    Some((db, layout))
}

/// The records in print order (the record list; table order when there is none).
fn printed_records(db: &Database) -> Vec<usize> {
    if db.record_order.is_empty() {
        return (0..db.records.len()).collect();
    }
    db.record_order
        .iter()
        .filter_map(|row| db.record_rows.binary_search(row).ok())
        .collect()
}

/// Every page of a database printed in its layout; `None` for other documents.
#[must_use]
pub fn database_items(
    doc: &Document,
    encoding: Encoding,
    page: &PageGeometry,
    measure: &dyn TextMeasure,
) -> Option<Vec<PlacedItem>> {
    let (db, layout) = printed_layout(doc)?;
    let objects = doc.zone_objects(layout.graphics_zone);
    let running = database_running_rects(doc, encoding, page, measure);
    let area = records_area(layout_area(doc, page.content), running);
    let clip = doc.page.as_ref().and_then(imageable_area);
    let records = printed_records(db);
    let key = |field: u8, record: usize| {
        let value = db.records.get(record).and_then(|r| r.get(usize::from(field)));
        value.map(|v| format!("{v:?}")).unwrap_or_default()
    };
    let bands = layout_bands(layout, &records, &key, area);
    let count = bands.iter().map(|band| band.page + 1).max().unwrap_or(1);
    let chains: BTreeMap<u16, super::frames::Chain> = objects
        .iter()
        .filter_map(|placed| match placed.object.kind {
            ObjectKind::TextFrame { zone_id, link_index } => {
                Some((zone_id, vec![(link_index, 0, bounds_rect(placed))]))
            }
            _ => None,
        })
        .collect();
    let print = FieldPrint {
        encoding,
        measure,
        fonts: FieldFonts::new(doc, db),
    };
    let mut items = Vec::new();
    for band in &bands {
        let numbers = PageNumbers {
            page: band.page + 1,
            count,
        };
        let context = ItemContext {
            chains: &chains,
            encoding,
            numbers,
            measure,
            in_front: &[],
        };
        let top: f32 = layout.parts[..band.part]
            .iter()
            .map(|p| f32::from(p.height))
            .sum();
        let height = f32::from(layout.parts[band.part].height);
        let range = (top + band.shift, top + height + band.shift);
        for placed in &objects {
            let (home, last) = (
                part_of(layout, placed.bounds.top),
                part_of(layout, placed.bounds.bottom - 0.5),
            );
            let spans = home != last;
            if !spans && home != band.part {
                continue;
            }
            let moved = moved(placed, area.x, band.shift);
            let mut drawn: Vec<RenderItem> = if placed.object.kind == ObjectKind::DatabaseField {
                field_items(doc, db, &moved, band, &records, &print)
            } else {
                let backdrop = frame_backdrop(doc, &moved);
                backdrop
                    .into_iter()
                    .chain(render_item(doc, &moved, &context))
                    .chain(picture_text_item(doc, &moved, encoding, measure))
                    .collect()
            };
            if spans && drawn.iter().all(can_cut) {
                drawn = drawn
                    .iter()
                    .flat_map(|item| cut(item, range.0, range.1))
                    .collect();
            } else if home != band.part {
                continue;
            }
            let shown = drawn
                .into_iter()
                .filter_map(|item| below(item, page.content.y))
                .map(|item| match clip {
                    Some(clip) => clip_to_area(item, clip),
                    None => item,
                });
            items.extend(shown.map(|item| PlacedItem {
                page: band.page,
                item,
            }));
        }
    }
    Some(items)
}

/// `item` without what lies above `top` (the printer's imageable area): text lines whose
/// baseline is above it, and shapes and pictures that end above it.
fn below(item: RenderItem, top: f32) -> Option<RenderItem> {
    match item {
        RenderItem::TextBlock(mut block) => {
            block.lines.retain(|line| line.baseline >= top);
            Some(RenderItem::TextBlock(block))
        }
        other => match super::sheet_objects::item_box(&other) {
            Some(rect) if rect.y + rect.height < top => None,
            _ => Some(other),
        },
    }
}

/// A text frame's own rectangle, behind its text: its fill unless white (the layouts' text
/// frames store opaque white fills AppleWorks does not paint over the shapes behind them,
/// public `Clients Horizons d'Aventures`; grey label boxes, public `Personnel Record`, it
/// does paint) and its border when it has a width.
fn frame_backdrop(doc: &Document, placed: &PlacedObject) -> Option<RenderItem> {
    if !matches!(placed.object.kind, ObjectKind::TextFrame { .. }) {
        return None;
    }
    let mut rectangle = placed.clone();
    rectangle.object.kind = ObjectKind::Rectangle;
    let RenderItem::Shape(mut shape) = shape_item(doc, &rectangle)? else {
        return None;
    };
    if shape.fill == Some(Rgb::WHITE) && shape.fill_pattern.is_none() && shape.gradient.is_none() {
        shape.fill = None;
    }
    if shape.stroke_width <= 0.0 {
        shape.stroke = None;
    }
    let paints = shape.fill.is_some() || shape.stroke.is_some() || shape.gradient.is_some();
    paints.then_some(RenderItem::Shape(shape))
}

/// The part (index) layout height `y` lies in (above the layout: the first part; below it: the
/// last). An object prints in the part holding its top; one reaching into later parts
/// prints in each of them, cut to its band (`db_clip`).
fn part_of(layout: &DatabaseLayout, y: f32) -> usize {
    let mut end = 0.0;
    for (index, part) in layout.parts.iter().enumerate() {
        end += f32::from(part.height);
        if y < end {
            return index;
        }
    }
    layout.parts.len().saturating_sub(1)
}

fn moved(placed: &PlacedObject, dx: f32, dy: f32) -> PlacedObject {
    PlacedObject {
        bounds: placed.bounds.translated(dx, dy),
        offset: (placed.offset.0 + dx, placed.offset.1 + dy),
        ..placed.clone()
    }
}
