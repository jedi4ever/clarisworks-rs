//! The objects of a graphics zone: shapes, pictures and frames that show
//! another zone (text box, group, spreadsheet, painting …).

use crate::graphics::geometry::{Point, Rect};
use crate::graphics::style::GraphicStyle;
use serde::Serialize;

/// The kind byte of the zone a frame shows (`DSET` byte 20).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum ZoneKind {
    Graphics,
    Text,
    Spreadsheet,
    Database,
    Painting,
    Presentation,
    Table,
    Unknown(u8),
    /// No zone with that id was found in the file.
    Missing,
}

impl ZoneKind {
    #[must_use]
    pub fn from_byte(byte: u8) -> ZoneKind {
        match byte {
            0 => ZoneKind::Graphics,
            1 => ZoneKind::Text,
            2 => ZoneKind::Spreadsheet,
            3 => ZoneKind::Database,
            4 => ZoneKind::Painting,
            5 => ZoneKind::Presentation,
            6 => ZoneKind::Table,
            other => ZoneKind::Unknown(other),
        }
    }
}

/// One vertex of a polygon or a smoothed (Bézier) path, in absolute points.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct PolygonPoint {
    pub at: Point,
    /// Control point of the curve arriving at this vertex.
    pub control_before: Point,
    /// Control point of the curve leaving this vertex.
    pub control_after: Point,
    /// True when the curves through this vertex are smooth.
    pub smooth: bool,
}

/// What an object is.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub enum ObjectKind {
    Rectangle,
    /// Corner radii in points.
    RoundRect {
        corner_width: f32,
        corner_height: f32,
    },
    Oval,
    /// A straight line between two absolute points.
    Line {
        start: Point,
        end: Point,
    },
    /// A QuickDraw arc: angles in degrees, clockwise from 12 o'clock.
    Arc {
        start_angle: i16,
        sweep_angle: i16,
    },
    /// Vertices in absolute points (empty when the point data was not found).
    Polygon {
        points: Vec<PolygonPoint>,
        closed: bool,
        smooth: bool,
    },
    /// A text box showing text zone `zone_id`; linked frames of one text
    /// share the zone and count up `link_index`.
    TextFrame {
        zone_id: u16,
        link_index: u16,
    },
    /// A nested group: graphics zone `zone_id` (in `Document::graphics`).
    Group {
        zone_id: u16,
    },
    /// A frame showing another kind of zone (spreadsheet, painting, table …).
    Zone {
        zone_id: u16,
        link_index: u16,
        kind: ZoneKind,
    },
    /// A picture; `data_offset` is the file offset of its PICT data
    /// (matches `Picture::offset`) when the data block was found.
    Picture {
        data_offset: Option<usize>,
    },
    Chart,
    /// A database field placed on a layout.
    DatabaseField,
    Movie,
    /// A QuickTime picture; `data_offset` is the file offset of its `QTIM`
    /// record (matches `Picture::offset`) when the record was found.
    QuickTime {
        data_offset: Option<usize>,
    },
    /// An object type byte with no known meaning.
    Unknown(u8),
}

/// One object of a graphics zone.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct GraphicObject {
    /// File offset of the object's record.
    pub offset: usize,
    /// Bounding box in points, relative to the zone's origin (for the main
    /// zone: the top-left corner of the first page's printable area).
    pub bounds: Rect,
    pub kind: ObjectKind,
    /// Drawing order inside the zone: 0 is drawn first (furthest back).
    pub z_order: u32,
    /// Page (1-based) once placed by `Document::layout`, else `None`.
    pub page: Option<u16>,
    pub style: GraphicStyle,
    /// Rotation in degrees (generations 4–6; 0 otherwise).
    pub rotation: i16,
    /// The raw zone-type byte (low nibble 4 = header/footer, 0xa = master page).
    pub zone_type: u8,
    /// The raw ordering field.
    pub ordering: i16,
}

impl GraphicObject {
    /// The zone this object shows, if it is a frame.
    #[must_use]
    pub fn linked_zone(&self) -> Option<u16> {
        match self.kind {
            ObjectKind::TextFrame { zone_id, .. }
            | ObjectKind::Group { zone_id }
            | ObjectKind::Zone { zone_id, .. } => Some(zone_id),
            _ => None,
        }
    }

    /// True for the master-page placeholder record (zone type 0xa).
    #[must_use]
    pub fn is_master_page(&self) -> bool {
        self.zone_type & 0xf == 0xa
    }
}
