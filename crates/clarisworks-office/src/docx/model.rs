//! The DOCX writer's model: what a Word document holds, in points and the renderer's own text
//! styles, before any XML. The builders (`crate::build`) fill it from a parsed document; the
//! spike cases (ADR 0078) build it by hand.

use clarisworks_render::model::{Rect, ShapeGeometry};
use clarisworks_render::style::{ParagraphFormat, Rgb, TextStyle};

/// A whole Word document.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct DocxDocument {
    /// The sections in order (at least one is written).
    pub sections: Vec<Section>,
    /// Footnotes, by id (ids start at 1): each note's paragraphs.
    pub footnotes: Vec<Vec<Para>>,
    /// Title, author, … for `docProps/core.xml`.
    pub properties: CoreProperties,
}

/// Document properties (Dublin Core in `docProps/core.xml`).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct CoreProperties {
    /// Title.
    pub title: String,
    /// Subject (AppleWorks' category).
    pub subject: String,
    /// Author.
    pub creator: String,
    /// Keywords.
    pub keywords: String,
    /// Description.
    pub description: String,
    /// Version.
    pub version: String,
    /// Created and modified time, `YYYY-MM-DDTHH:MM:SSZ`; left out when `None`.
    pub created: Option<String>,
}

/// One section: its page, columns, running header and footer, and body.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Section {
    /// Page size and margins.
    pub page: PageSpec,
    /// Column lefts and widths from the content area's left, in points; one column when empty.
    pub columns: Vec<(f32, f32)>,
    /// Starts on a new page (else continuous, below the previous section).
    pub new_page: bool,
    /// The running header's paragraphs (none: no header).
    pub header: Vec<Para>,
    /// The running footer's paragraphs.
    pub footer: Vec<Para>,
    /// The first page goes without header and footer (`w:titlePg`).
    pub title_page: bool,
    /// The body blocks.
    pub blocks: Vec<Block>,
}

/// Page size and margins in points.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PageSpec {
    /// Paper width.
    pub width: f32,
    /// Paper height.
    pub height: f32,
    /// Top margin.
    pub top: f32,
    /// Right margin.
    pub right: f32,
    /// Bottom margin.
    pub bottom: f32,
    /// Left margin.
    pub left: f32,
    /// Distance from the paper's top to the header.
    pub header: f32,
    /// Distance from the paper's bottom to the footer.
    pub footer: f32,
}

impl Default for PageSpec {
    fn default() -> Self {
        PageSpec {
            width: 612.0,
            height: 792.0,
            top: 72.0,
            right: 72.0,
            bottom: 72.0,
            left: 72.0,
            header: 36.0,
            footer: 36.0,
        }
    }
}

/// A body block.
#[derive(Debug, Clone, PartialEq)]
pub enum Block {
    /// A paragraph.
    Paragraph(Para),
    /// A table in the text.
    Table(Table),
}

/// A paragraph.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Para {
    /// Indents, spacing, tabs, alignment.
    pub format: ParagraphFormat,
    /// Its contents in order.
    pub runs: Vec<Piece>,
    /// Starts on a new page.
    pub page_break_before: bool,
    /// Starts in the next column.
    pub column_break_before: bool,
    /// The style of the paragraph mark (sets an empty paragraph's height).
    pub mark: Option<TextStyle>,
    /// Objects placed at fixed page positions, anchored to this paragraph.
    pub anchored: Vec<Anchored>,
}

/// Something inside a paragraph.
#[derive(Debug, Clone, PartialEq)]
pub enum Piece {
    /// Text in one style (tabs and line breaks stay in the text as `\t` and `\n`).
    Text(String, TextStyle),
    /// A field Word fills in: the page number or the page count.
    Field(FieldKind, TextStyle),
    /// A footnote reference (note id, from 1).
    NoteRef(usize, TextStyle),
    /// A picture in the line, `width` x `height` points.
    Picture(Picture),
}

/// Fields Word computes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FieldKind {
    /// The current page number.
    Page,
    /// The number of pages.
    Pages,
}

/// A PNG picture and the size it shows at.
#[derive(Debug, Clone, PartialEq)]
pub struct Picture {
    /// The PNG (or JPEG, see `jpeg`) bytes.
    pub bytes: Vec<u8>,
    /// The bytes are a JPEG stream (else PNG).
    pub jpeg: bool,
    /// Width in points.
    pub width: f32,
    /// Height in points.
    pub height: f32,
}

/// An object at a fixed place on the page (page coordinates, points).
#[derive(Debug, Clone, PartialEq)]
pub struct Anchored {
    /// Where it goes on the page.
    pub rect: Rect,
    /// Drawn behind the text (else in front).
    pub behind: bool,
    /// What it is.
    pub kind: AnchorKind,
}

/// The kinds of placed objects.
#[derive(Debug, Clone, PartialEq)]
pub enum AnchorKind {
    /// A picture filling the rectangle.
    Picture(Picture),
    /// A text box (no insets) with its paragraphs, optional fill and border.
    TextBox(TextBoxSpec),
    /// A vector shape in page coordinates.
    Shape(ShapeSpec),
}

/// A text box.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TextBoxSpec {
    /// The paragraphs inside.
    pub paragraphs: Vec<Para>,
    /// Background colour.
    pub fill: Option<Rgb>,
    /// Border colour and width in points.
    pub line: Option<(Rgb, f32)>,
}

/// A shape with fill and line.
#[derive(Debug, Clone, PartialEq)]
pub struct ShapeSpec {
    /// The outline in page coordinates.
    pub geometry: ShapeGeometry,
    /// Fill colour.
    pub fill: Option<Rgb>,
    /// Line colour and width in points.
    pub line: Option<(Rgb, f32)>,
}

pub use super::table_model::{Cell, Row, Table};
