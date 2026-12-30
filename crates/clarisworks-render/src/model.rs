//! The intermediate layout model: pages of absolutely placed items.
//!
//! Coordinates are PDF points with the origin at the page's top-left corner and y growing
//! downwards. Every source of content (body text, headers, frames, tables, pictures) becomes
//! items here; the PDF writer only draws what this model says.

pub use crate::shape_model::{GradientFill, GradientGeometry, ShapeGeometry, ShapeItem};
pub use crate::shape_paint::{PatternFill, Rotation, PATTERN_TILE};
use crate::style::TextStyle;

/// A rectangle in points.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Rect {
    /// Left edge.
    pub x: f32,
    /// Top edge.
    pub y: f32,
    /// Width.
    pub width: f32,
    /// Height.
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
    /// Width in points.
    pub width: f32,
    /// Height in points.
    pub height: f32,
}

/// One output page.
#[derive(Debug, Clone, PartialEq)]
pub struct RenderPage {
    /// The page's size.
    pub size: PageSize,
    /// Items in painting order (later items are drawn on top).
    pub items: Vec<RenderItem>,
    /// The part of the page that shows; items are cut to it (a drawing page shows its cell of
    /// the canvas, ADR 0045). `None`: the whole page.
    pub clip: Option<Rect>,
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
    /// The lines, top to bottom.
    pub lines: Vec<TextLine>,
    /// A turn of the whole block about a point (a rotated text frame), `None` upright.
    pub rotation: Option<Rotation>,
}

/// One line: a baseline and the styled segments on it.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TextLine {
    /// Absolute y of the baseline.
    pub baseline: f32,
    /// The segments on the line, left to right.
    pub segments: Vec<TextSegment>,
}

/// Characters drawn with one style from one start point.
#[derive(Debug, Clone, PartialEq)]
pub struct TextSegment {
    /// Absolute x where the first glyph starts.
    pub x: f32,
    /// Advance width of the whole segment (for underline and strike-through).
    pub width: f32,
    /// The characters to draw.
    pub text: String,
    /// How they look.
    pub style: TextStyle,
    /// An inline object placed here by layout; lifted into page items before writing.
    pub inline: Option<crate::inline_object::InlineRef>,
    /// The page field or footnote mark of its run ([`crate::run_field`]).
    pub field: Option<crate::run_field::RunField>,
}

/// RGBA pixels, row-major, 4 bytes per pixel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RgbaImage {
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
    /// `width * height * 4` bytes of RGBA, row-major.
    pub pixels: Vec<u8>,
    /// The JPEG stream the pixels were decoded from, when there is one: the PDF
    /// and HTML writers embed it as it is instead of the pixels.
    pub jpeg: Option<std::sync::Arc<Vec<u8>>>,
    /// The PDF document the picture is (QuickTime `'PDF '` pictures): the PDF writer embeds
    /// its first page as vectors (ADR 0030), the HTML writer draws it as pixels at its image
    /// mode's resolution (ADR 0047); `pixels` then only hold a light grey stand-in for when
    /// the page does not draw.
    pub pdf: Option<std::sync::Arc<Vec<u8>>>,
}

/// An image placed on the page.
#[derive(Debug, Clone, PartialEq)]
pub struct ImageItem {
    /// Where the image is drawn (it is scaled to fill it).
    pub rect: Rect,
    /// The pixels.
    pub image: RgbaImage,
    /// A turn about a point (a rotated picture object), `None` upright.
    pub rotation: Option<Rotation>,
    /// Drawn mirrored left to right inside `rect` (before any turn).
    pub mirrored: bool,
}

/// A table: column widths and row heights from `rect`'s top-left, plus cell text.
#[derive(Debug, Clone, PartialEq)]
pub struct TableItem {
    /// The table's area.
    pub rect: Rect,
    /// Width of each column in points.
    pub column_widths: Vec<f32>,
    /// Height of each row in points.
    pub row_heights: Vec<f32>,
    /// Cell text, already laid out inside each cell's rectangle.
    pub cells: Vec<TextBlock>,
    /// The rectangle each cell's text is clipped to, parallel to `cells` (a cell's own
    /// rectangle, or the empty cells its text spills over); missing entries do not clip.
    pub clips: Vec<Rect>,
    /// Draw the cell grid.
    pub grid: bool,
}
