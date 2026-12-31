//! AppleWorks 6 tables (Insert Table) in reading order: a table's cell texts are read where
//! the table sits in the body, in its cell list's order (row by row). That is the order of
//! the cells on AppleWorks's page and the order libmwaw sends them
//! (`ClarisWksTable::sendZone`); the text boxes in the cells' graphics zone follow the order
//! the cells were typed in, and AppleWorks draws them last box first (the public
//! `writer__ClarisWorks_6.0.cwk`, printed in the emulator, ADR 0075). The cells' graphics
//! zone is linked by no object, so it is no page root of its own.

use crate::layout::reading_order::Sender;
use crate::layout::text_pieces::TextPiece;
use crate::layout::zone_graph::ZoneGraph;
use crate::{Aw6Table, ObjectKind};
use std::collections::HashSet;

/// The table whose zone is `zone_id`.
fn table<'a>(graph: &ZoneGraph<'a>, zone_id: u16) -> Option<&'a Aw6Table> {
    graph.doc.aw6_tables.iter().find(|t| t.zone_id == zone_id)
}

/// Graphics zones holding only text boxes of table cells: read with their table, never as
/// page children.
#[must_use]
pub fn cell_groups(graph: &ZoneGraph) -> HashSet<u16> {
    let cells: HashSet<u16> = graph
        .doc
        .aw6_tables
        .iter()
        .flat_map(|t| t.cells.iter().filter_map(|c| c.text_zone))
        .collect();
    if cells.is_empty() {
        return HashSet::new();
    }
    graph
        .groups
        .iter()
        .filter(|(_, zone)| {
            !zone.objects.is_empty()
                && zone.objects.iter().all(
                    |o| matches!(o.kind, ObjectKind::TextFrame { zone_id, .. } if cells.contains(&zone_id)),
                )
        })
        .map(|(&id, _)| id)
        .collect()
}

impl Sender<'_, '_> {
    /// Sends the cell texts of the table zone `zone_id`, one cell per line, in cell order.
    pub fn send_table(&mut self, zone_id: u16) {
        let Some(table) = table(self.graph, zone_id) else {
            return;
        };
        for cell in &table.cells {
            if let Some(text) = cell.text_zone {
                self.order.push(TextPiece::Break);
                self.emit(text);
            }
        }
        self.order.push(TextPiece::Break);
    }
}
