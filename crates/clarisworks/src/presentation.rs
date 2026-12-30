//! AppleWorks 6 presentations: the `PresentationDef` zone (`DSET` kind 5, zone 1) and the
//! three slide lists that follow it (libmwaw `ClarisWksPresentation::readZone1/2`).
//!
//! Layout (`docs/format/presentations.md`; evidence: AppleWorks 6's six presentation
//! templates and the emulator-made synthetic documents): the zone's header holds, at
//! bytes 52 and 56 from the `DSET` tag, the drawing zone with the background objects and
//! the master group every slide shows first. Then three lists, each a 32-bit count and
//! that many entries (32-bit zone id, 32-bit 8, 32-bit name length, the name, the 32-bit
//! transition): the master slides, the slides in show order, and the notes pages (the n-th
//! notes page belongs to the n-th slide).

use crate::byte_reader::ByteReader;
use crate::graphics::parse_zone_header;
use serde::Serialize;

/// Zone kind byte of the presentation zone.
const KIND_PRESENTATION: u8 = 5;
/// Offsets from the `DSET` tag of the background and master zone ids.
const BACKGROUND_AT: usize = 52;
const MASTER_AT: usize = 56;
/// The fixed part of a list entry: zone id, the constant 8, name length, transition.
const ENTRY_FIXED: usize = 16;
/// The second field of every entry seen (12 template and synthetic files).
const ENTRY_MARK: u32 = 8;
/// Longest name kept: AppleWorks limits slide names to a Pascal string.
const MAX_NAME: usize = 255;

/// One entry of a slide list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SlideEntry {
    /// The graphics zone (group) holding the slide's objects.
    pub zone_id: u16,
    /// The name shown in the Controls palette, raw bytes in the document encoding.
    pub name: Vec<u8>,
    /// A slide's transition: its index in the Controls palette's pop-up (0 none, 1 Box,
    /// 2 Circle, 3 Diamond, 4 Heart, 5 Star, 6 Keyhole, 7 Fade, …); 0 for master slides and
    /// notes pages. Kept as show metadata, never drawn.
    pub transition: u32,
}

/// One slide in show order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Slide {
    /// The slide itself (zone, name).
    pub entry: SlideEntry,
    /// The graphics zone of its notes page (a slide thumbnail and the notes text box).
    pub notes_zone: Option<u16>,
}

/// The presentation model of an AppleWorks 6 presentation document.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Presentation {
    /// The drawing zone holding the background objects every slide shows.
    pub background_zone: u16,
    /// The master group: every slide, master and notes page links it as its first object.
    pub master_zone: u16,
    /// The master slides (Controls palette, Masters tab), in palette order.
    pub masters: Vec<SlideEntry>,
    /// The slides in show order.
    pub slides: Vec<Slide>,
    /// Whether [`crate::Document::layout`] prints each slide's notes page after it. Off as
    /// parsed: AppleWorks prints the slides only unless asked; renderers set it for their
    /// notes option.
    pub notes_pages: bool,
}

impl Presentation {
    /// True when `zone_id` is one of the slides (not a master slide or a notes page).
    #[must_use]
    pub fn is_slide(&self, zone_id: u16) -> bool {
        self.slides.iter().any(|s| s.entry.zone_id == zone_id)
    }
}

/// Reads the presentation zone and its lists; `None` when the file has none or a list
/// does not validate (every entry must fit the file and hold the constant 8).
pub fn parse_presentation(reader: &ByteReader, max_slides: usize) -> Option<Presentation> {
    let header = reader
        .find_tags(*b"DSET")
        .filter_map(|offset| parse_zone_header(reader, offset))
        .find(|h| h.kind == KIND_PRESENTATION)?;
    let background_zone = u16::try_from(reader.u32_at(header.offset + BACKGROUND_AT)?).ok()?;
    let master_zone = u16::try_from(reader.u32_at(header.offset + MASTER_AT)?).ok()?;
    let mut at = header.end;
    let masters = read_list(reader, &mut at, max_slides)?;
    let slides = read_list(reader, &mut at, max_slides)?;
    let notes = read_list(reader, &mut at, max_slides)?;
    let slides = slides
        .into_iter()
        .enumerate()
        .map(|(index, entry)| Slide {
            entry,
            notes_zone: notes.get(index).map(|n| n.zone_id),
        })
        .collect();
    Some(Presentation {
        background_zone,
        master_zone,
        masters,
        slides,
        notes_pages: false,
    })
}

/// One list at `*at`, which moves past it.
fn read_list(reader: &ByteReader, at: &mut usize, max: usize) -> Option<Vec<SlideEntry>> {
    let count = reader.u32_at(*at)? as usize;
    *at += 4;
    // Cap before allocating: each entry takes at least 16 bytes of the file.
    if count > max || reader.slice(*at, count.checked_mul(ENTRY_FIXED)?).is_none() {
        return None;
    }
    let mut entries = Vec::with_capacity(count);
    for _ in 0..count {
        let zone_id = u16::try_from(reader.u32_at(*at)?).ok()?;
        let len = reader.u32_at(*at + 8)? as usize;
        if reader.u32_at(*at + 4)? != ENTRY_MARK || len > MAX_NAME {
            return None;
        }
        let name = reader.slice(*at + 12, len)?.to_vec();
        let transition = reader.u32_at(*at + 12 + len)?;
        entries.push(SlideEntry {
            zone_id,
            name,
            transition,
        });
        *at += ENTRY_FIXED + len;
    }
    Some(entries)
}

#[cfg(test)]
#[path = "presentation_test.rs"]
mod tests;
