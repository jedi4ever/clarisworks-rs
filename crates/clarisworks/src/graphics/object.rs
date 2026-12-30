//! The objects of a graphics zone: shapes, pictures and frames that show
//! another zone (text box, group, spreadsheet, painting …).

use crate::graphics::chart::Chart;
use crate::graphics::geometry::{Point, Rect};
use crate::graphics::style::GraphicStyle;
use crate::graphics::wrap_and_fill::FillKind;
use serde::Serialize;

/// The kind byte of the zone a frame shows (`DSET` byte 20).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum ZoneKind {
    /// A drawing (graphics) zone.
    Graphics,
    /// A text zone.
    Text,
    /// A spreadsheet zone.
    Spreadsheet,
    /// A database zone.
    Database,
    /// A painting (bitmap) zone.
    Painting,
    /// A presentation zone.
    Presentation,
    /// A table zone (AppleWorks 6).
    Table,
    /// A kind byte with no known meaning.
    Unknown(u8),
    /// No zone with that id was found in the file.
    Missing,
}

impl ZoneKind {
    /// The kind for a stored kind byte.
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
    /// The vertex.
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
    /// A rectangle filling `bounds`.
    Rectangle,
    /// Corner radii in points.
    RoundRect {
        /// Horizontal corner radius.
        corner_width: f32,
        /// Vertical corner radius.
        corner_height: f32,
    },
    /// An oval filling `bounds`.
    Oval,
    /// A straight line between two absolute points.
    Line {
        /// Start point.
        start: Point,
        /// End point.
        end: Point,
    },
    /// A QuickDraw arc: angles in degrees, clockwise from 12 o'clock.
    Arc {
        /// Start angle.
        start_angle: i16,
        /// Sweep angle (negative: anticlockwise).
        sweep_angle: i16,
    },
    /// Vertices in absolute points (empty when the point data was not found).
    Polygon {
        /// The vertices in order.
        points: Vec<PolygonPoint>,
        /// Whether the last vertex joins the first.
        closed: bool,
        /// Whether the path is smoothed (Bézier curves through the vertices).
        smooth: bool,
    },
    /// A text box showing text zone `zone_id`; linked frames of one text
    /// share the zone and count up `link_index`.
    TextFrame {
        /// The text zone shown.
        zone_id: u16,
        /// Which of the zone's linked frames this is (0 = first).
        link_index: u16,
    },
    /// A nested group: graphics zone `zone_id` (in `Document::graphics`).
    Group {
        /// The nested graphics zone.
        zone_id: u16,
    },
    /// A frame showing another kind of zone (spreadsheet, painting, table …).
    Zone {
        /// The zone shown.
        zone_id: u16,
        /// Which of the zone's linked frames this is (0 = first).
        link_index: u16,
        /// The kind of zone shown.
        kind: ZoneKind,
    },
    /// A picture; `data_offset` is the file offset of its PICT data
    /// (matches `Picture::offset`) when the data block was found.
    Picture {
        /// File offset of the PICT data, when found.
        data_offset: Option<usize>,
    },
    /// A chart, with what its data blocks decode to (`None` when they were not found or
    /// do not validate; generations 4–5 only).
    Chart(Option<Box<Chart>>),
    /// A database field placed on a layout.
    DatabaseField,
    /// A movie.
    Movie,
    /// A QuickTime picture; `data_offset` is the file offset of its `QTIM`
    /// record (matches `Picture::offset`) when the record was found.
    QuickTime {
        /// File offset of the `QTIM` record, when found.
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
    /// What the object is.
    pub kind: ObjectKind,
    /// Drawing order inside the zone: 0 is drawn first (furthest back).
    pub z_order: u32,
    /// Page (1-based) once placed by `Document::layout`, else `None`.
    pub page: Option<u16>,
    /// Line, fill and wrap.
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

    /// A picture drawn mirrored left to right: record byte 1 holds 2 in its fill bits
    /// (0x08). Corpus: the two public pictures that store it print mirrored (AppleWorks 6
    /// in the emulator: `Garage Sale Sign`'s left arrow is its right arrow turned round;
    /// `One-Fold BW`'s glasses, also turned 180, print upside down). libmwaw ignores it.
    #[must_use]
    pub fn is_mirrored(&self) -> bool {
        matches!(self.kind, ObjectKind::Picture { .. }) && self.style.fill_kind == FillKind::Unknown(2)
    }

    /// True for the master-page placeholder record (zone type 0xa).
    #[must_use]
    pub fn is_master_page(&self) -> bool {
        self.zone_type & 0xf == 0xa
    }
}
