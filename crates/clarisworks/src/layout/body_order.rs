//! Reading order for documents that are neither word processing nor
//! drawings (presentations, paintings, tables without their own grid):
//! the body text (zone 1) with its tokens, or, without a body, every
//! text zone that no footnote or inline-graphic token shows, in file
//! order (libmwaw sends only zones nobody else shows,
//! `ClarisWksDocument::exploreZonesGraph`).

use crate::layout::reading_order::Sender;
use crate::layout::text_pieces::TextPiece;
use crate::layout::zone_graph::{ZoneGraph, MAIN_ZONE};
use crate::{Document, Token};
use std::collections::HashSet;

/// Text pieces of the body, or of every frame no token shows.
#[must_use]
pub fn body_reading_order(doc: &Document) -> Vec<TextPiece> {
    let graph = ZoneGraph::new(doc);
    let mut sender = Sender {
        graph: &graph,
        order: vec![],
        consumed: HashSet::new(),
        active: HashSet::new(),
        notes: 0,
        inline: 0,
    };
    if graph.texts.contains_key(&MAIN_ZONE) {
        sender.emit(MAIN_ZONE);
        return sender.order;
    }
    let shown = zones_shown_by_tokens(&graph);
    for frame in &doc.text_frames {
        if !shown.contains(&frame.zone_id) {
            sender.emit(frame.zone_id);
        }
    }
    sender.order
}

/// Every zone a token links to, and what those zones show in turn.
fn zones_shown_by_tokens(graph: &ZoneGraph) -> HashSet<u16> {
    let mut todo: Vec<u16> = graph
        .texts
        .values()
        .flat_map(|frame| frame.tokens.iter().filter_map(Token::linked_zone))
        .collect();
    let mut seen = HashSet::new();
    while let Some(id) = todo.pop() {
        if seen.insert(id) {
            todo.extend(graph.children_of(id));
        }
    }
    seen
}
