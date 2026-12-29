//! Which header and footer zones a word-processing document shows on its
//! first page (libmwaw `ClarisWksText::updatePageSpanList`): the sections
//! of the body text form page spans; sections that keep the previous
//! header/footer merge into it; a title page has none. Text of the first
//! span's headers and footers comes before the body in libmwaw's text
//! output; headers and footers of later spans are only reached at the end.

use crate::layout::zone_graph::{ZoneGraph, MAIN_ZONE};
use crate::FramePosition;

/// Header/footer zones of the first page span, or `None` when the body
/// has no sections (then the header/footer typed text zones are used).
#[must_use]
pub fn first_span_header_footer(graph: &ZoneGraph) -> Option<Vec<u16>> {
    let sections = &graph.texts.get(&MAIN_ZONE)?.flow.sections;
    sections.first()?;
    let mut index = 0;
    let section = loop {
        let start = index;
        while index + 1 < sections.len() && sections[index + 1].continuous_header_footer {
            index += 1;
        }
        match sections.get(index + 1) {
            None => break sections[start],
            Some(next) if next.first_page < 0 => return Some(vec![]),
            Some(next) if next.first_page > 0 => break sections[start],
            Some(_) => index += 1,
        }
    };
    if section.has_title_page {
        return Some(vec![]);
    }
    let ids = section.header_footer;
    let mut zones = Vec::new();
    for (slot, &id) in ids.iter().enumerate() {
        let repeats_previous = slot % 2 == 1 && id == ids[slot - 1];
        if id != 0 && !repeats_previous && !zones.contains(&id) {
            zones.push(id);
        }
    }
    Some(zones)
}

/// Header then footer text zones, by the text-type nibble.
#[must_use]
pub fn typed_header_footer(graph: &ZoneGraph) -> Vec<u16> {
    let mut zones = Vec::new();
    for position in [FramePosition::Header, FramePosition::Footer] {
        zones.extend(
            graph
                .texts
                .values()
                .filter(|f| f.position == position)
                .map(|f| f.zone_id),
        );
    }
    zones
}
