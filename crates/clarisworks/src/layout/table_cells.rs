//! Graphics zones that hold an AppleWorks 6 table's cell text boxes (`docs/format/aw6-tables.md`).
//! No object links them, so the zone graph takes them for roots; the renderer draws their
//! text inside the table's cells, so page placement leaves them out (ADR 0074).

use crate::{Document, ObjectKind};
use std::collections::HashSet;

/// Ids of the graphics zones whose objects are all text boxes of table cells.
#[must_use]
pub fn table_cell_zones(doc: &Document) -> HashSet<u16> {
    let cells: HashSet<u16> = doc
        .aw6_tables
        .iter()
        .flat_map(|table| &table.cells)
        .filter_map(|cell| cell.text_zone)
        .collect();
    if cells.is_empty() {
        return HashSet::new();
    }
    doc.graphics
        .iter()
        .filter(|zone| {
            !zone.objects.is_empty()
                && zone.objects.iter().all(
                    |o| matches!(o.kind, ObjectKind::TextFrame { zone_id, .. } if cells.contains(&zone_id)),
                )
        })
        .map(|zone| zone.zone_id)
        .collect()
}
