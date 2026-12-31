//! The order in which text zones are read out, following how libmwaw's
//! ClarisWorks parser sends zones to a text document
//! (`ClarisWksParser::parse`, `ClarisWksGraph::sendPageChild`,
//! `sendGroupChild`, `sendGroup`, `ClarisWksText::flushExtra`):
//!
//! 1. word processing: header then footer text;
//! 2. a drawing's master page, then every root graphics zone: its objects
//!    in record order; groups recurse, text frames give their text; zones
//!    libmwaw turns into pictures (see `picture_rules`) are consumed silently;
//! 3. word processing: the body (zone 1) if not sent yet;
//! 4. every text zone not reached yet, in id order.
//!
//! AppleWorks 6 tables read their cells where the table sits (`table_order`).

use crate::layout::header_footer::{first_span_header_footer, title_page_header_footer, typed_header_footer};
use crate::layout::pages::{page_count, page_height_for, page_of};
use crate::layout::picture_rules::{
    group_as_picture, object_as_picture, text_as_picture, zones_to_send, Sendable, MAX_NESTING,
};
use crate::layout::text_pieces::TextPiece;
use crate::layout::zone_graph::{Role, ZoneGraph, MAIN_ZONE};
use crate::{Document, DocumentKind, ObjectKind, ZoneKind};
use std::collections::HashSet;

pub(super) struct Sender<'g, 'a> {
    pub graph: &'g ZoneGraph<'a>,
    pub order: Vec<TextPiece>,
    pub consumed: HashSet<u16>,
    /// Groups being sent (guards cyclic links).
    pub active: HashSet<u16>,
    /// Footnotes numbered so far.
    pub notes: u32,
    /// Inline graphics and notes being sent (their text runs on, no line break).
    pub inline: usize,
}

impl Sender<'_, '_> {
    /// Marks a zone drawn as a picture, and what it shows, as consumed.
    pub fn consume(&mut self, id: u16) {
        let mut todo = vec![id];
        while let Some(next) = todo.pop() {
            if !self.consumed.insert(next) {
                continue;
            }
            if let Some(frame) = self.graph.texts.get(&next) {
                todo.extend(
                    frame
                        .tokens
                        .iter()
                        .filter_map(crate::Token::linked_zone)
                        .filter(|&z| z > 0),
                );
            } else {
                let shown = zones_to_send(self.graph, next).0;
                todo.extend(shown.iter().filter_map(|s| s.object.linked_zone()));
            }
        }
    }

    fn is_body(&self, sendable: &Sendable) -> bool {
        sendable
            .object
            .linked_zone()
            .is_some_and(|c| self.graph.role(c) == Role::Main)
    }

    fn send_page_children(&mut self, id: u16) {
        let Some(zone) = self.graph.groups.get(&id) else {
            return;
        };
        let height = page_height_for(self.graph, zone);
        for sendable in zones_to_send(self.graph, id).0 {
            let on_page = page_of(sendable.object.bounds, height).is_some_and(|(p, _)| p > 0);
            if on_page && !self.is_body(&sendable) {
                self.send_child(&sendable, 0);
            }
        }
    }

    fn send_child(&mut self, sendable: &Sendable, depth: usize) {
        let object = sendable.object;
        match object.kind {
            ObjectKind::Group { zone_id } => {
                if !sendable.linked && group_as_picture(self.graph, zone_id, depth) {
                    self.consume(zone_id);
                } else {
                    self.send_group(zone_id, depth + 1);
                }
            }
            ObjectKind::TextFrame { zone_id, .. } => {
                let textured = object.style.has_textured_fill();
                if !sendable.linked && textured && text_as_picture(self.graph, zone_id) {
                    self.consume(zone_id);
                } else {
                    self.emit(zone_id);
                }
            }
            ObjectKind::Zone {
                zone_id,
                kind: ZoneKind::Table,
                ..
            } => {
                self.send_table(zone_id);
            }
            _ => {}
        }
    }

    pub fn send_group(&mut self, id: u16, depth: usize) {
        if depth > MAX_NESTING || !self.active.insert(id) {
            return;
        }
        let main_group = matches!(self.graph.role(id), Role::Main | Role::Master);
        let (children, has_main) = zones_to_send(self.graph, id);
        let (body, rest): (Vec<_>, Vec<_>) = children.into_iter().partition(|s| self.is_body(s));
        let height = self
            .graph
            .groups
            .get(&id)
            .map_or(0.0, |z| page_height_for(self.graph, z));
        let page = |s: &Sendable| page_of(s.object.bounds, height).map(|(p, _)| p);
        let mut index = 0;
        while index < rest.len() {
            let mut end = index;
            while !main_group
                && end < rest.len()
                && page(&rest[end]) == page(&rest[index])
                && object_as_picture(self.graph, &rest[end], depth + 1)
            {
                end += 1;
            }
            if end - index >= 2 {
                let bundled: Vec<u16> = rest[index..end]
                    .iter()
                    .filter_map(|s| s.object.linked_zone())
                    .collect();
                for child in bundled {
                    self.consume(child);
                }
                index = end;
            } else {
                self.send_child(&rest[index], depth);
                index += 1;
            }
        }
        if has_main {
            self.emit(MAIN_ZONE);
        }
        for sendable in &body {
            self.send_child(sendable, depth);
        }
        self.active.remove(&id);
    }
}

/// Text pieces in reading order (only zones with a parsed text frame).
#[must_use]
pub fn text_reading_order(doc: &Document) -> Vec<TextPiece> {
    let graph = ZoneGraph::new(doc);
    let mut sender = Sender {
        graph: &graph,
        order: vec![],
        consumed: HashSet::new(),
        active: HashSet::new(),
        notes: 0,
        inline: 0,
    };
    let word_processing = doc.header.kind == DocumentKind::WordProcessing;
    if let Some(master) = graph.master {
        // libmwaw sends the master page once per page.
        let before = sender.consumed.clone();
        for _ in 0..page_count(&graph) {
            sender.consumed.clone_from(&before);
            sender.send_page_children(master);
        }
    }
    let cell_groups = crate::layout::table_order::cell_groups(&graph);
    for &root in graph.roots.iter().filter(|r| !cell_groups.contains(r)) {
        sender.send_page_children(root);
    }
    if word_processing {
        let zones = first_span_header_footer(&graph).unwrap_or_else(|| typed_header_footer(&graph));
        for id in zones {
            if graph.groups.contains_key(&id) {
                sender.send_group(id, 1);
            } else {
                sender.emit(id);
            }
        }
    }
    if word_processing {
        sender.send_body_after_title_page(&title_page_header_footer(&graph));
    }
    let rest: Vec<u16> = graph.texts.keys().copied().collect();
    for id in rest {
        sender.emit(id);
    }
    sender.order
}
