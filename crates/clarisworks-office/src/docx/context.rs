//! Relationships of one part (`_rels/*.rels`) and the media files the whole package shares.

use crate::xml::Xml;

/// Relationship type of an image.
pub const IMAGE: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/image";

/// The relationships of one part and the ids of the drawings in it.
#[derive(Debug, Default)]
pub struct PartContext {
    /// (id, type, target) in order.
    pub rels: Vec<(String, String, String)>,
    /// Media files added so far (shared by every part of the package).
    pub media: Vec<(String, Vec<u8>)>,
    /// Next drawing object id (unique in the package; the caller carries it on).
    pub next_drawing: u32,
}

impl PartContext {
    /// A context for one part, continuing the package's media and drawing ids.
    #[must_use]
    pub fn new(media: Vec<(String, Vec<u8>)>, next_drawing: u32) -> Self {
        PartContext {
            rels: Vec::new(),
            media,
            next_drawing: next_drawing.max(1),
        }
    }

    /// Adds a relationship and returns its id (`rId1`, `rId2`, …).
    pub fn relate(&mut self, kind: &str, target: &str) -> String {
        let id = format!("rId{}", self.rels.len() + 1);
        self.rels.push((id.clone(), kind.to_string(), target.to_string()));
        id
    }

    /// Stores a picture as `word/media/imageN.png|jpeg` and relates it; returns the id.
    pub fn add_image(&mut self, bytes: &[u8], jpeg: bool) -> String {
        let extension = if jpeg { "jpeg" } else { "png" };
        let index = self
            .media
            .iter()
            .position(|(_, stored)| stored.as_slice() == bytes);
        let name = if let Some(index) = index {
            self.media[index].0.clone()
        } else {
            let name = format!("image{}.{extension}", self.media.len() + 1);
            self.media.push((name.clone(), bytes.to_vec()));
            name
        };
        let target = format!("media/{name}");
        if let Some((id, _, _)) = self.rels.iter().find(|(_, _, t)| *t == target) {
            return id.clone();
        }
        self.relate(IMAGE, &target)
    }

    /// A fresh drawing object id.
    pub fn drawing_id(&mut self) -> u32 {
        let id = self.next_drawing;
        self.next_drawing += 1;
        id
    }

    /// The part's `.rels` XML, or `None` when it has no relationships.
    #[must_use]
    pub fn rels_xml(&self) -> Option<String> {
        (!self.rels.is_empty()).then(|| rels_xml(&self.rels))
    }
}

/// A relationships part listing `(id, type, target)`.
#[must_use]
pub fn rels_xml(rels: &[(String, String, String)]) -> String {
    let mut xml = Xml::document();
    xml.open(
        "Relationships",
        &[(
            "xmlns",
            "http://schemas.openxmlformats.org/package/2006/relationships",
        )],
    );
    for (id, kind, target) in rels {
        xml.empty("Relationship", &[("Id", id), ("Type", kind), ("Target", target)]);
    }
    xml.finish()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_same_picture_is_stored_and_related_once() {
        let mut context = PartContext::new(Vec::new(), 0);
        let a = context.add_image(b"png-a", false);
        let b = context.add_image(b"png-a", false);
        let c = context.add_image(b"jpg", true);
        assert_eq!((a.as_str(), b.as_str(), c.as_str()), ("rId1", "rId1", "rId2"));
        assert_eq!(context.media[1].0, "image2.jpeg");
        assert!(context
            .rels_xml()
            .unwrap()
            .contains("Target=\"media/image1.png\""));
    }

    #[test]
    fn drawing_ids_start_at_one_and_count_up() {
        let mut context = PartContext::new(Vec::new(), 0);
        assert_eq!((context.drawing_id(), context.drawing_id()), (1, 2));
        assert!(PartContext::default().rels_xml().is_none());
    }
}
