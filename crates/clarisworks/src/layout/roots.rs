//! Root zones: zones no other zone shows, then, for zones only reachable
//! through a cycle, the smallest unvisited id (libmwaw
//! `ClarisWksDocument::exploreZonesGraph`). A visited set bounds the walk,
//! so cyclic links cannot loop.

use crate::layout::zone_graph::ZoneGraph;
use std::collections::BTreeSet;

/// Graphics zones to send page by page, header/footer and master zones excluded.
#[must_use]
pub fn find_roots(graph: &ZoneGraph) -> Vec<u16> {
    let all = graph.zone_ids();
    let mut not_done: BTreeSet<u16> = all.clone();
    let mut roots: Vec<u16> = all
        .iter()
        .copied()
        .filter(|&id| graph.fathers_of(id).next().is_none())
        .collect();
    let mut queue: BTreeSet<u16> = roots.iter().copied().collect();
    while !not_done.is_empty() {
        let id = if let Some(first) = queue.pop_first() {
            first
        } else {
            let Some(&first) = not_done.first() else { break };
            roots.push(first);
            first
        };
        visit(graph, id, &mut not_done);
    }
    roots
        .into_iter()
        .filter(|id| {
            graph.groups.contains_key(id) && !graph.is_header_footer(*id) && graph.master != Some(*id)
        })
        .collect()
}

fn visit(graph: &ZoneGraph, start: u16, not_done: &mut BTreeSet<u16>) {
    let mut stack = vec![start];
    while let Some(id) = stack.pop() {
        if not_done.remove(&id) {
            stack.extend(graph.children_of(id));
        }
    }
}
