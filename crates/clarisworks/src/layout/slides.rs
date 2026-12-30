//! Pages of an AppleWorks 6 presentation (`Document::layout`): one page per slide in show
//! order, each the slide's objects (its first object links the master group, so the
//! master's background objects come first, underneath) placed in the page's printable
//! area. AppleWorks prints exactly these pages (6 templates: 15 slides, 15 printed pages,
//! no notes). With [`crate::Presentation::notes_pages`] set, each slide's notes page
//! follows it: the notes zone's objects, without the master link (its frame is empty).

use crate::layout::placement::{zone_objects, PageLayout, PlacedObject};
use crate::{Document, ObjectKind, PageSetup, Presentation};

/// The pages of a presentation, or `None` for a document without slides.
#[must_use]
pub fn slide_pages(doc: &Document) -> Option<Vec<PageLayout>> {
    let show = doc.presentation.as_ref().filter(|s| !s.slides.is_empty())?;
    let setup = doc.page.clone().unwrap_or_else(PageSetup::letter);
    let (width, height) = setup.paper_size();
    let origin = (setup.margins.left, setup.margins.top);
    let mut pages = Vec::new();
    for slide in &show.slides {
        let mut zones = vec![(slide.entry.zone_id, false)];
        if show.notes_pages {
            zones.extend(slide.notes_zone.map(|zone| (zone, true)));
        }
        for (zone, notes) in zones {
            let number = u16::try_from(pages.len() + 1).unwrap_or(u16::MAX);
            let objects = page_objects(doc, show, zone, notes, origin);
            pages.push(PageLayout {
                number,
                width,
                height,
                objects,
            });
        }
    }
    Some(pages)
}

/// The objects of zone `zone` moved to the printable area; a notes page drops the master.
fn page_objects(
    doc: &Document,
    show: &Presentation,
    zone: u16,
    notes: bool,
    origin: (f32, f32),
) -> Vec<PlacedObject> {
    let mut objects = zone_objects(doc, zone);
    if notes {
        let master = show.master_zone;
        let mut inside_master = std::collections::HashSet::from([master]);
        objects.retain(|placed| {
            if let ObjectKind::Group { zone_id } = placed.object.kind {
                if inside_master.contains(&placed.zone_id) {
                    inside_master.insert(zone_id);
                }
            }
            !inside_master.contains(&placed.zone_id) && placed.object.linked_zone() != Some(master)
        });
    }
    for placed in &mut objects {
        placed.bounds = placed.bounds.translated(origin.0, origin.1);
        placed.offset = (placed.offset.0 + origin.0, placed.offset.1 + origin.1);
    }
    objects
}
