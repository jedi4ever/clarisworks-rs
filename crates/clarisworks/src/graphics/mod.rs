//! The graphics layer: graphics zones (`DSET` kind 0) and their objects —
//! shapes, pictures, and frames that place text boxes, groups and other
//! zones on the page. Layout: `docs/format/graphics.md`; decisions: ADR 0014.

mod chart;
mod geometry;
mod group_data;
mod object;
mod pattern;
mod polygon;
mod record;
mod shape;
mod style;
mod wallpaper;
mod wrap_and_fill;
mod zone;
mod zone_header;

pub(crate) use chart::resolve_chart_fonts;
pub use chart::{Chart, ChartAxis, ChartSeries, ChartText};
pub use geometry::{Point, Rect};
pub use object::{GraphicObject, ObjectKind, PolygonPoint, ZoneKind};
pub(crate) use pattern::pattern_coverage;
pub use pattern::{is_two_colour_pattern, pattern_rows};
pub use style::{FillKind, GraphicStyle, Wrap};
pub use wallpaper::wallpaper_colour;
pub use zone::GraphicsZone;
pub(crate) use zone_header::parse_zone_header;

use crate::byte_reader::ByteReader;
use crate::limits::{LimitExceeded, LimitKind, Limits};
use crate::{Generation, TextFrame};
use std::collections::HashMap;

/// Highest zone kind byte in use (6 = table).
const MAX_ZONE_KIND: u8 = 6;

/// Every graphics zone in the file, in file order, with zone links
/// resolved against the kinds of all zones found (ADR 0014).
///
/// # Errors
///
/// [`LimitExceeded`] once the zones hold more objects than
/// [`Limits::max_graphic_objects`] (checked after each zone; a zone's
/// records must fit in the file, so one zone is bounded by its size).
pub fn find_graphics_zones(
    reader: &ByteReader,
    generation: Generation,
    text_frames: &[TextFrame],
    limits: &Limits,
) -> Result<Vec<GraphicsZone>, LimitExceeded> {
    let mut kinds: HashMap<u16, u8> = text_frames.iter().map(|frame| (frame.zone_id, 1)).collect();
    let mut zones = Vec::new();
    let mut objects = 0usize;
    for offset in reader.find_tags(*b"DSET") {
        if let Some(zone) = zone::parse_graphics_zone(reader, offset, generation) {
            objects = objects.saturating_add(zone.objects.len());
            limits.check(LimitKind::GraphicObjects, objects)?;
            kinds.entry(zone.zone_id).or_insert(0);
            zones.push(zone);
        } else if let Some((zone_id, kind)) = zone_kind(reader, offset) {
            kinds.entry(zone_id).or_insert(kind);
        }
    }
    zone::resolve_links(&mut zones, &kinds);
    Ok(zones)
}

/// Id and kind byte of any zone start whose size fits the file.
fn zone_kind(reader: &ByteReader, offset: usize) -> Option<(u16, u8)> {
    let size = reader.u32_at(offset.checked_add(4)?)? as usize;
    reader.slice(offset, size.checked_add(8)?)?;
    let kind = reader.u8_at(offset + 20)?;
    (size >= 16 && kind <= MAX_ZONE_KIND && reader.u8_at(offset + 21)? == 0)
        .then_some((reader.u16_at(offset + 22)?, kind))
}
