//! Pictures shown by an inline graphic token (`TokenKind::Graphic`): the
//! picture objects of the graphics zone the token names, matched to
//! [`Picture`]s by the data offset the graphics parser found for them
//! (`ObjectKind::Picture::data_offset`; libmwaw
//! `ClarisWksGraph::readGroupData`), and QuickTime objects by their `QTIM`
//! record (`ObjectKind::QuickTime::data_offset`). Such a group is anchored to a
//! character, not to a page, so no page layout places it.
//! Private test set: 33 of 45 pages that missed one coloured element had
//! such an inline picture (`docs/format/pictures.md`).

use crate::{Document, ObjectKind, Picture};

impl Document {
    /// The pictures graphics zone `zone_id` shows, in object order
    /// (empty when the zone or its picture data is unknown).
    #[must_use]
    pub fn inline_pictures(&self, zone_id: u16) -> Vec<&Picture> {
        let Some(zone) = self.graphics.iter().find(|z| z.zone_id == zone_id) else {
            return Vec::new();
        };
        zone.objects
            .iter()
            .filter_map(|object| match object.kind {
                ObjectKind::Picture { data_offset } | ObjectKind::QuickTime { data_offset } => data_offset,
                _ => None,
            })
            .filter_map(|offset| self.pictures.iter().find(|p| p.offset == offset))
            .collect()
    }
}
