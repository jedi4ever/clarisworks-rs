//! Builds AppleWorks 6 presentations for tests, mirroring `docs/format/presentations.md`:
//! the presentation zone (`DSET` kind 5) and its three slide lists, a background drawing
//! zone, the master group linking it, and per slide a group whose first object links the
//! master, then its text boxes.
#![allow(dead_code, clippy::cast_possible_truncation, clippy::cast_precision_loss)]

use super::graphics::{graphics_zone, record, RecordSpec};
use super::header;
use super::layout::{text_zone, FRAME};

/// Zone ids the builder uses for the shared parts.
pub const BACKGROUND: u16 = 2;
pub const MASTER: u16 = 3;
const PRESENTATION: u8 = 5;

/// One slide: its name, its text boxes and its notes text.
pub struct SlideSpec<'a> {
    pub name: &'a str,
    pub texts: Vec<&'a [u8]>,
    pub notes: &'a [u8],
}

/// The presentation zone: no records, a 52-byte header naming the background and master.
pub fn presentation_zone(background: u16, master: u16) -> Vec<u8> {
    let mut out = b"DSET".to_vec();
    out.extend_from_slice(&64u32.to_be_bytes());
    for v in [0u16, 0xffff, 0, 6, 52, 1] {
        out.extend_from_slice(&v.to_be_bytes());
    }
    out.extend_from_slice(&[PRESENTATION, 0, 0, 1]);
    out.resize(72, 0);
    out[52..56].copy_from_slice(&u32::from(background).to_be_bytes());
    out[56..60].copy_from_slice(&u32::from(master).to_be_bytes());
    out
}

/// One slide list: a count, then (zone id, 8, name length, name, 0) per entry.
pub fn slide_list(entries: &[(u16, &str)]) -> Vec<u8> {
    let mut out = (entries.len() as u32).to_be_bytes().to_vec();
    for &(zone_id, name) in entries {
        for v in [u32::from(zone_id), 8, name.len() as u32] {
            out.extend_from_slice(&v.to_be_bytes());
        }
        out.extend_from_slice(name.as_bytes());
        out.extend_from_slice(&0u32.to_be_bytes());
    }
    out
}

fn link(zone_id: u16, bounds: [f32; 4]) -> Vec<u8> {
    record(6, &RecordSpec::zone_link(bounds, zone_id, 0))
}

const SLIDE: [f32; 4] = [0.0, 0.0, 480.0, 640.0];

/// A presentation with one master slide ("Bullets", a title box reading "Master title"),
/// a background rectangle (top 10, left 20) and `slides`; zone ids from 10 up.
pub fn presentation(slides: &[SlideSpec]) -> Vec<u8> {
    let mut zones: Vec<Vec<u8>> = Vec::new();
    let background = record(6, &RecordSpec::new(3, [10.0, 20.0, 40.0, 120.0]));
    zones.push(graphics_zone(6, BACKGROUND, &[background]));
    zones.push(graphics_zone(6, MASTER, &[link(BACKGROUND, SLIDE)]));
    let mut next = 10u16;
    let mut group = |zones: &mut Vec<Vec<u8>>, texts: &[&[u8]], top: f32| -> u16 {
        let id = next;
        let mut records = vec![link(MASTER, SLIDE)];
        for (index, text) in texts.iter().enumerate() {
            let box_id = id + 1 + index as u16;
            let y = top + 100.0 * index as f32;
            records.push(link(box_id, [y, 60.0, y + 60.0, 580.0]));
            zones.push(text_zone(6, box_id, FRAME, text));
        }
        zones.push(graphics_zone(6, id, &records));
        next += 1 + texts.len() as u16;
        id
    };
    let master = group(&mut zones, &[b"Master title"], 50.0);
    let mut slide_ids = Vec::new();
    let mut notes_ids = Vec::new();
    for slide in slides {
        slide_ids.push((group(&mut zones, &slide.texts, 50.0), slide.name));
        notes_ids.push((group(&mut zones, &[slide.notes], 320.0), ""));
    }
    let mut out = header(6, PRESENTATION, 1500);
    out.extend_from_slice(&presentation_zone(BACKGROUND, MASTER));
    out.extend_from_slice(&slide_list(&[(master, "Bullets")]));
    out.extend_from_slice(&slide_list(&slide_ids));
    out.extend_from_slice(&slide_list(&notes_ids));
    for zone in zones {
        out.extend_from_slice(&zone);
    }
    out
}
