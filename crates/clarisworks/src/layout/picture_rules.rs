//! Which objects of a group are sent, and which zones libmwaw turns into
//! a generated picture instead of text (`ClarisWksGraph::updateGroup`,
//! `canSendAsGraphic`, `ClarisWksText::canSendTextAsGraphic`). Text
//! inside such a picture does not appear in libmwaw's text output.

use crate::layout::pages::common_page;
use crate::layout::zone_graph::{Role, ZoneGraph, MAIN_ZONE};
use crate::{GraphicObject, ObjectKind, TokenKind, ZoneKind};
use std::collections::{HashMap, HashSet};

/// Zone links nest at most this deep.
pub const MAX_NESTING: usize = 32;

/// One object to send and whether it is one of several linked frames.
pub struct Sendable<'a> {
    pub object: &'a GraphicObject,
    pub linked: bool,
}

/// The objects of group `id` to send, plus whether it holds the body:
/// links to missing zones, to header/footer zones (outside a header/footer
/// group), to zone 1, and repeated (zone, link index) pairs are dropped.
#[must_use]
pub fn zones_to_send<'a>(graph: &ZoneGraph<'a>, id: u16) -> (Vec<Sendable<'a>>, bool) {
    let Some(zone) = graph.groups.get(&id) else {
        return (vec![], false);
    };
    let header_footer_block = graph.is_header_footer(id);
    let mut has_main = false;
    let mut seen = HashSet::new();
    let mut link_counts: HashMap<u16, usize> = HashMap::new();
    let mut kept = Vec::new();
    for object in &zone.objects {
        if let Some(child) = object.linked_zone() {
            if !graph.exists(child) || (!header_footer_block && graph.is_header_footer(child)) {
                continue;
            }
            if child == MAIN_ZONE {
                has_main = true;
                continue;
            }
            if !seen.insert((child, link_index(object))) {
                continue;
            }
            *link_counts.entry(child).or_default() += 1;
        }
        kept.push(object);
    }
    let sendables = kept
        .into_iter()
        .map(|object| Sendable {
            object,
            linked: object
                .linked_zone()
                .is_some_and(|c| link_counts.get(&c).copied().unwrap_or(0) > 1),
        })
        .collect();
    (sendables, has_main)
}

/// The link index of a frame (0 for the first of linked frames).
#[must_use]
pub fn link_index(object: &GraphicObject) -> u16 {
    match object.kind {
        ObjectKind::TextFrame { link_index, .. } | ObjectKind::Zone { link_index, .. } => link_index,
        _ => 0,
    }
}

/// True when zone `id` would become a generated picture.
#[must_use]
pub fn zone_as_picture(graph: &ZoneGraph, id: u16, depth: usize) -> bool {
    if depth > MAX_NESTING {
        return false;
    }
    match graph.kind(id) {
        Some(ZoneKind::Graphics) => group_as_picture(graph, id, depth),
        Some(ZoneKind::Text) => text_as_picture(graph, id),
        Some(ZoneKind::Painting) => true,
        _ => false,
    }
}

/// A frame or untyped group whose objects share one page and can all be pictures.
#[must_use]
pub fn group_as_picture(graph: &ZoneGraph, id: u16, depth: usize) -> bool {
    if depth > MAX_NESTING || !matches!(graph.role(id), Role::Frame | Role::Unknown) {
        return false;
    }
    let Some(zone) = graph.groups.get(&id) else {
        return false;
    };
    if common_page(graph, zone).is_none() {
        return false;
    }
    zones_to_send(graph, id)
        .0
        .iter()
        .all(|s| object_as_picture(graph, s, depth + 1))
}

/// An unlinked object whose zone (if any) can be a picture; embedded
/// pictures, movies and `QuickTime` objects cannot.
#[must_use]
pub fn object_as_picture(graph: &ZoneGraph, sendable: &Sendable, depth: usize) -> bool {
    let embedded = matches!(
        sendable.object.kind,
        ObjectKind::Picture { .. } | ObjectKind::Movie | ObjectKind::QuickTime
    );
    !embedded
        && !sendable.linked
        && sendable
            .object
            .linked_zone()
            .map_or(true, |child| zone_as_picture(graph, child, depth))
}

/// One section with one column and no footnote or inline-graphic token.
#[must_use]
pub fn text_as_picture(graph: &ZoneGraph, id: u16) -> bool {
    let Some(frame) = graph.texts.get(&id) else {
        return false;
    };
    let sections = &frame.flow.sections;
    let simple_sections = sections.len() <= 1 && sections.iter().all(|s| s.columns <= 1);
    let simple_tokens = frame
        .flow
        .tokens
        .iter()
        .all(|t| !matches!(t.kind, TokenKind::Footnote | TokenKind::Graphic));
    simple_sections && simple_tokens
}
