//! The intermediate layout model: pages of absolutely placed items.
//!
//! Coordinates are PDF points with the origin at the page's top-left corner and y growing
//! downwards. Every source of content (body text, headers, frames, tables, pictures) becomes
//! items here; the PDF writer only draws what this model says.

pub use crate::shape_paint::{PatternFill, Rotation, PATTERN_TILE};
use crate::style::{Rgb, TextStyle};

/// A rectangle in points.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl Rect {
    /// The bottom edge (`y + height`).
    #[must_use]
    pub fn bottom(&self) -> f32 {
        self.y + self.height
    }

    /// The right edge (`x + width`).
    #[must_use]
    pub fn right(&self) -> f32 {
        self.x + self.width
    }
}

/// Page size in points.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PageSize {
    pub width: f32,
    pub height: f32,
}

/// One output page.
#[derive(Debug, Clone, PartialEq)]
pub struct RenderPage {
    pub size: PageSize,
    /// Items in painting order (later items are drawn on top).
    pub items: Vec<RenderItem>,
}

/// Something drawn on a page.
#[derive(Debug, Clone, PartialEq)]
pub enum RenderItem {
    /// Laid-out text (body, header, footer, text box, footnote).
    TextBlock(TextBlock),
    /// A raster image scaled into `rect`.
    Image(ImageItem),
    /// A vector shape.
    Shape(ShapeItem),
    /// A grid of cells (spreadsheet range, database records).
    Table(TableItem),
}

/// Lines of text already broken and positioned.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TextBlock {
    /// The area the text was laid out in (lines may not leave it).
    pub rect: Rect,
    pub lines: Vec<TextLine>,
}

/// One line: a baseline and the styled segments on it.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TextLine {
    /// Absolute y of the baseline.
    pub baseline: f32,
    pub segments: Vec<TextSegment>,
}

/// Characters drawn with one style from one start point.
#[derive(Debug, Clone, PartialEq)]
pub struct TextSegment {
    /// Absolute x where the first glyph starts.
    pub x: f32,
    /// Advance width of the whole segment (for underline and strike-through).
    pub width: f32,
    pub text: String,
    pub style: TextStyle,
    /// An inline object placed here by layout; lifted into page items before writing.
    pub inline: Option<crate::inline_object::InlineRef>,
    /// The page field or footnote mark of its run ([`crate::run_field`]).
    pub field: Option<crate::run_field::RunField>,
}

/// RGBA pixels, row-major, 4 bytes per pixel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RgbaImage {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
    /// The JPEG stream the pixels were decoded from, when there is one: the PDF
    /// and HTML writers embed it as it is instead of the pixels.
    pub jpeg: Option<std::sync::Arc<Vec<u8>>>,
    /// The PDF document the picture is (QuickTime `'PDF '` pictures): the PDF writer embeds
    /// its first page as vectors; `pixels` then only hold a light grey stand-in (ADR 0030).
    pub pdf: Option<std::sync::Arc<Vec<u8>>>,
}

/// An image placed on the page.
#[derive(Debug, Clone, PartialEq)]
pub struct ImageItem {
    pub rect: Rect,
    pub image: RgbaImage,
}

/// The outline of a vector shape, in absolute page coordinates.
#[derive(Debug, Clone, PartialEq)]
pub enum ShapeGeometry {
    Line {
        from: (f32, f32),
        to: (f32, f32),
    },
    Rectangle(Rect),
    /// Rectangle with corner radius.
    RoundRect {
        rect: Rect,
        radius: f32,
    },
    Oval(Rect),
    /// Points joined in order; closed polygons repeat no point.
    Polyline {
        points: Vec<(f32, f32)>,
        closed: bool,
    },
}

/// A shape with its fill and stroke (`None` means not painted).
#[derive(Debug, Clone, PartialEq)]
pub struct ShapeItem {
    pub geometry: ShapeGeometry,
    pub fill: Option<Rgb>,
    pub stroke: Option<Rgb>,
    pub stroke_width: f32,
    /// A gradient painted instead of `fill` (which then holds its mean colour).
    pub gradient: Option<GradientFill>,
    /// A tiled pattern painted instead of `fill` (which then holds its mean colour).
    pub fill_pattern: Option<PatternFill>,
    /// A tiled pattern the line is drawn with instead of `stroke` (its mean colour).
    pub stroke_pattern: Option<PatternFill>,
    /// The whole shape (geometry and paints) turned about a centre.
    pub rotation: Option<Rotation>,
}

/// A gradient fill in absolute page coordinates; stops are (offset 0..=1, colour),
/// ascending, and the end colours carry on beyond the geometry.
#[derive(Debug, Clone, PartialEq)]
pub struct GradientFill {
    pub geometry: GradientGeometry,
    pub stops: Vec<(f32, Rgb)>,
}

/// Where a gradient's offsets lie on the page.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum GradientGeometry {
    /// Offset 0 at `from`, 1 at `to`, constant across the line.
    Linear { from: (f32, f32), to: (f32, f32) },
    /// Offset 0 at `centre`, 1 on the circle of `radius`.
    Radial { centre: (f32, f32), radius: f32 },
}

/// A table: column widths and row heights from `rect`'s top-left, plus cell text.
#[derive(Debug, Clone, PartialEq)]
pub struct TableItem {
    pub rect: Rect,
    pub column_widths: Vec<f32>,
    pub row_heights: Vec<f32>,
    /// Cell text, already laid out inside each cell's rectangle.
    pub cells: Vec<TextBlock>,
    /// The rectangle each cell's text is clipped to, parallel to `cells` (a cell's own
    /// rectangle, or the empty cells its text spills over); missing entries do not clip.
    pub clips: Vec<Rect>,
    /// Draw the cell grid.
    pub grid: bool,
}
