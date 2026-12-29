//! Which header and footer zones a word-processing document shows on its
//! first page (libmwaw `ClarisWksText::updatePageSpanList`): the sections
//! of the body text form page spans; sections that keep the previous
//! header/footer merge into it; a title page has none. Text of the first
//! span's headers and footers comes before the body in libmwaw's text
//! output; headers and footers of later spans are only reached at the end.

use crate::layout::reading_order::Sender;
use crate::layout::text_pieces::TextPiece;
use crate::layout::zone_graph::{ZoneGraph, MAIN_ZONE};
use crate::{FramePosition, TextSection};

const PAGE_BREAK: u8 = 0x0b;

/// Header/footer zones of the first page span, or `None` when the body
/// has no sections (then the header/footer typed text zones are used).
#[must_use]
pub fn first_span_header_footer(graph: &ZoneGraph) -> Option<Vec<u16>> {
    let sections = &graph.texts.get(&MAIN_ZONE)?.sections;
    sections.first()?;
    Some(match first_span(sections) {
        Some(section) if !section.has_title_page => span_zones(section),
        _ => vec![],
    })
}

/// Header/footer zones of a first span that starts with a title page:
/// libmwaw opens their page span, and prints their text, where page 2
/// starts (`docs/format/text-content.md`).
#[must_use]
pub fn title_page_header_footer(graph: &ZoneGraph) -> Vec<u16> {
    let sections = graph.texts.get(&MAIN_ZONE).map_or(&[][..], |f| &f.sections[..]);
    first_span(sections)
        .filter(|section| section.has_title_page)
        .map(span_zones)
        .unwrap_or_default()
}

/// The section that gives the first page span its header and footer;
/// `None` without sections or when a later section starts before page 0.
fn first_span(sections: &[TextSection]) -> Option<TextSection> {
    sections.first()?;
    let mut index = 0;
    loop {
        let start = index;
        while index + 1 < sections.len() && sections[index + 1].continuous_header_footer {
            index += 1;
        }
        match sections.get(index + 1) {
            None => return Some(sections[start]),
            Some(next) if next.first_page < 0 => return None,
            Some(next) if next.first_page > 0 => return Some(sections[start]),
            Some(_) => index += 1,
        }
    }
}

/// A section's header and footer zones, each once.
fn span_zones(section: TextSection) -> Vec<u16> {
    let ids = section.header_footer;
    let mut zones = Vec::new();
    for (slot, &id) in ids.iter().enumerate() {
        let repeats_previous = slot % 2 == 1 && id == ids[slot - 1];
        if id != 0 && !repeats_previous && !zones.contains(&id) {
            zones.push(id);
        }
    }
    zones
}

impl Sender<'_, '_> {
    /// Sends the body with `zones` (header and footer after a title page)
    /// at the body's first page break; without one, the body alone.
    pub fn send_body_after_title_page(&mut self, zones: &[u16]) {
        let has_break = self
            .graph
            .texts
            .get(&MAIN_ZONE)
            .is_some_and(|f| f.text.contains(&PAGE_BREAK));
        if zones.is_empty() || !has_break || self.consumed.contains(&MAIN_ZONE) {
            self.emit(MAIN_ZONE);
            return;
        }
        let before = self.order.len();
        for &id in zones {
            if self.graph.groups.contains_key(&id) {
                self.send_group(id, 1);
            } else {
                self.emit(id);
            }
        }
        let mut header_footer: Vec<TextPiece> = self.order.drain(before..).collect();
        header_footer.push(TextPiece::Break);
        let body_start = self.order.len();
        self.emit(MAIN_ZONE);
        let text = &self.graph.texts[&MAIN_ZONE].text;
        let split = self.order[body_start..].iter().position(|piece| {
            matches!(piece, TextPiece::Zone { zone_id: MAIN_ZONE, range } if text[range.clone()].contains(&PAGE_BREAK))
        });
        let Some(index) = split.map(|i| body_start + i) else {
            self.order.extend(header_footer);
            return;
        };
        let TextPiece::Zone { range, .. } = self.order[index].clone() else {
            return;
        };
        let cut = range.start
            + text[range.clone()]
                .iter()
                .position(|&b| b == PAGE_BREAK)
                .unwrap_or(0)
            + 1;
        self.order[index] = TextPiece::Zone {
            zone_id: MAIN_ZONE,
            range: range.start..cut,
        };
        header_footer.push(TextPiece::Zone {
            zone_id: MAIN_ZONE,
            range: cut..range.end,
        });
        let at = index + 1;
        self.order.splice(at..at, header_footer);
    }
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
