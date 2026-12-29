//! What the writer knows about a paragraph before it is written: pieces of styled text,
//! line breaks, footnote anchors and pictures, plus the paragraph's ruler and style name.

use crate::style::ParagraphFormat;

/// The face flags Markdown can show.
// Mirrors ClarisWorks' independent face bits.
#[allow(clippy::struct_excessive_bools)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Face {
    /// Bold.
    pub bold: bool,
    /// Italic.
    pub italic: bool,
    /// Underlined.
    pub underline: bool,
    /// Struck through.
    pub strike: bool,
}

/// One piece of a paragraph.
#[derive(Debug, Clone, PartialEq)]
pub enum Inline {
    /// Text in one face; `size` in points.
    Text {
        /// The characters.
        text: String,
        /// Their face.
        face: Face,
        /// Font size in points.
        size: f32,
    },
    /// A line break inside the paragraph (LF).
    LineBreak,
    /// A footnote anchor: the footnote frame's zone id.
    NoteRef(u16),
    /// An inline graphic: indexes into `Document::pictures`.
    Pictures(Vec<usize>),
    /// The start of a link's text: the link's index into `Document::marks`.
    LinkStart(u32),
    /// The end of the link's text.
    LinkEnd,
    /// The place of a bookmark (its index into `Document::marks`).
    Bookmark(u32),
}

/// One paragraph with its ruler.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct MdParagraph {
    /// The paragraph's pieces in order.
    pub inlines: Vec<Inline>,
    /// The paragraph's ruler.
    pub format: ParagraphFormat,
    /// The named style of the paragraph, when its style is named directly.
    pub style_name: Option<String>,
    /// The list label of the paragraph's ruler (`Ruler::list`), when it has one.
    pub list: Option<clarisworks::ListLabel>,
}

impl MdParagraph {
    /// The paragraph's text without markup (pictures and notes left out).
    #[must_use]
    pub fn plain(&self) -> String {
        self.inlines
            .iter()
            .map(|inline| match inline {
                Inline::Text { text, .. } => text.as_str(),
                Inline::LineBreak => "\n",
                _ => "",
            })
            .collect()
    }
}
