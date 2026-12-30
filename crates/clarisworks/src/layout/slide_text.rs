//! Plain-text reading order of an AppleWorks 6 presentation: slide by slide in show order,
//! each slide's text boxes in drawing order (the master's objects left out), then the text
//! of its notes page, as libmwaw's `mwaw2text` writes them (`ClarisWksPresentation`; the six
//! AppleWorks templates match it word for word). Slides are separated by a blank line where
//! `mwaw2text` writes a `##### Page N #####` marker.

use crate::layout::placement::zone_objects;
use crate::layout::reading_order::Sender;
use crate::layout::text_pieces::TextPiece;
use crate::layout::zone_graph::ZoneGraph;
use crate::{Document, ObjectKind, Presentation};
use std::collections::HashSet;

/// The text pieces of every slide and its notes, or `None` for a document without slides.
#[must_use]
pub fn slide_reading_order(doc: &Document) -> Option<Vec<TextPiece>> {
    let show = doc.presentation.as_ref().filter(|s| !s.slides.is_empty())?;
    let graph = ZoneGraph::new(doc);
    let mut sender = Sender {
        graph: &graph,
        order: vec![],
        consumed: HashSet::new(),
        active: HashSet::new(),
        notes: 0,
        inline: 0,
    };
    for (index, slide) in show.slides.iter().enumerate() {
        if index > 0 {
            sender.order.push(TextPiece::Break);
            sender.order.push(TextPiece::Literal("\n".into()));
        }
        let zones = std::iter::once(slide.entry.zone_id).chain(slide.notes_zone);
        for zone in zones {
            for text in doc.slide_text_zones(zone) {
                sender.emit(text);
            }
        }
    }
    Some(sender.order)
}

impl Document {
    /// The text boxes a slide, master slide or notes page (graphics zone `zone`) shows, in
    /// drawing order, without those of the master every slide shows.
    #[must_use]
    pub fn slide_text_zones(&self, zone: u16) -> Vec<u16> {
        self.presentation
            .as_ref()
            .map_or_else(Vec::new, |show| text_boxes(self, show, zone))
    }
}

/// The text zones zone `zone` shows, in drawing order, without the master's.
fn text_boxes(doc: &Document, show: &Presentation, zone: u16) -> Vec<u16> {
    let mut master = HashSet::from([show.master_zone]);
    let mut texts = Vec::new();
    for placed in zone_objects(doc, zone) {
        let in_master = master.contains(&placed.zone_id);
        match placed.object.kind {
            ObjectKind::Group { zone_id } if in_master || zone_id == show.master_zone => {
                master.insert(zone_id);
            }
            ObjectKind::TextFrame { zone_id, .. } if !in_master => texts.push(zone_id),
            _ => {}
        }
    }
    texts
}
