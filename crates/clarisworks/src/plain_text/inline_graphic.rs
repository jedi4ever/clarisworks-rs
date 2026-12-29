//! Text of inline graphics, following libmwaw's choice of what it draws
//! as a picture (`ClarisWksGraph::sendGroup`, `canSendAsGraphic`): a
//! group whose objects can all be drawn becomes one picture, and so does
//! every run of two or more drawable neighbours inside a group that
//! cannot. Text inside such a picture is not part of the text output;
//! a text box sent on its own is. Pictures (QuickDraw, movies) cannot be
//! drawn into a picture, so a group holding one keeps its text boxes.

use super::{Renderer, MAX_DEPTH};
use crate::{GroupObject, TokenKind, ZoneKind};

impl Renderer<'_> {
    /// What an inline-graphic token on zone `zone_id` contributes.
    pub(super) fn inline_graphic(&mut self, zone_id: u16) -> String {
        let frames = self.frames;
        if let Some(frame) = frames.iter().find(|f| f.zone_id == zone_id) {
            return self.frame(frame);
        }
        if self.open.len() >= MAX_DEPTH || self.open.contains(&zone_id) || self.drawable(zone_id, 0) {
            return String::new();
        }
        self.open.push(zone_id);
        let text = self.group_text(self.objects(zone_id));
        self.open.pop();
        text
    }

    fn group_text(&mut self, objects: &[GroupObject]) -> String {
        let mut parts = Vec::new();
        let mut index = 0;
        while index < objects.len() {
            let run = objects[index..]
                .iter()
                .take_while(|object| self.drawable_object(**object, 0))
                .count();
            if run > 1 {
                index += run; // drawn together as one picture
                continue;
            }
            if let GroupObject::Zone { zone_id } = objects[index] {
                parts.push(self.inline_graphic(zone_id));
            }
            index += 1;
        }
        parts.retain(|part| !part.is_empty());
        parts.join("\n")
    }

    fn drawable_object(&self, object: GroupObject, depth: usize) -> bool {
        match object {
            GroupObject::Zone { zone_id } => self.drawable(zone_id, depth + 1),
            GroupObject::Picture => false,
            GroupObject::Shape | GroupObject::Chart | GroupObject::DataBox | GroupObject::Other(_) => true,
        }
    }

    /// Whether zone `zone_id` can be drawn into a picture: a text frame
    /// without footnotes or inline graphics, a bitmap, or a group whose
    /// objects all can. Spreadsheets, databases and unknown zones cannot.
    fn drawable(&self, zone_id: u16, depth: usize) -> bool {
        if depth > MAX_DEPTH {
            return false;
        }
        if let Some(frame) = self.frames.iter().find(|f| f.zone_id == zone_id) {
            return frame
                .tokens
                .iter()
                .all(|t| !matches!(t.kind, TokenKind::Footnote { .. } | TokenKind::Graphic { .. }));
        }
        match self.zones.iter().find(|z| z.zone_id == zone_id) {
            Some(zone) if zone.kind == ZoneKind::Bitmap => true,
            Some(zone) if zone.kind == ZoneKind::Graphics => zone
                .objects
                .iter()
                .all(|object| self.drawable_object(*object, depth)),
            _ => false,
        }
    }
}
