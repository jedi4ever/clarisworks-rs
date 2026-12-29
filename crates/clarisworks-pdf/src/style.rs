//! Text and paragraph styles, independent of any PDF or font library.

pub use crate::colour_font::{FontFamily, Rgb};

/// How one run of characters looks.
// The four face flags mirror ClarisWorks' independent face bits; an enum would not fit.
#[allow(clippy::struct_excessive_bools)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TextStyle {
    pub family: FontFamily,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub strike_through: bool,
    /// Size in points.
    pub size: f32,
    pub color: Rgb,
    /// Horizontal scale of the glyphs: 1 draws the bundled face as is; narrow and
    /// condensed Mac fonts (Arial Narrow …) draw it narrower (`fonts::width_for_font_name`).
    pub width: f32,
    /// The classic Mac font the run names, whose QuickDraw metrics set the line height
    /// (ADR 0023); `None` uses the drawn face's own metrics.
    pub mac_font: Option<crate::fonts::MacFont>,
    /// Points the baseline is raised (negative: lowered) for superscript and subscript.
    pub rise: f32,
    /// The link this text belongs to: an index into `Document::marks`, resolved by a
    /// [`crate::links::LinkTable`] (ADR 0028).
    pub link: Option<u32>,
    /// The bookmark placed on this text (an index into `Document::marks`).
    pub bookmark: Option<u32>,
}

impl Default for TextStyle {
    fn default() -> Self {
        TextStyle {
            family: FontFamily::Serif,
            bold: false,
            italic: false,
            underline: false,
            strike_through: false,
            size: 12.0,
            color: Rgb::BLACK,
            width: 1.0,
            mac_font: None,
            rise: 0.0,
            link: None,
            bookmark: None,
        }
    }
}

/// Characters that share one style.
#[derive(Debug, Clone, PartialEq)]
pub struct StyledText {
    pub text: String,
    pub style: TextStyle,
    /// A character-anchored picture or group this run stands for (its text is then
    /// [`crate::inline_object::OBJECT_CHARACTER`]).
    pub inline: Option<crate::inline_object::InlineRef>,
    /// A page field or footnote mark the page layout settles ([`crate::run_field`]).
    pub field: Option<crate::run_field::RunField>,
}

impl StyledText {
    /// Plain text in one style.
    #[must_use]
    pub fn plain(text: impl Into<String>, style: TextStyle) -> Self {
        StyledText {
            text: text.into(),
            style,
            inline: None,
            field: None,
        }
    }
}

/// Horizontal alignment of a paragraph's lines.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Alignment {
    #[default]
    Left,
    Center,
    Right,
    /// Lines except the last (and those ending at a soft break) stretch to both edges:
    /// the slack is shared by the spaces after the line's last tab.
    Justify,
}

/// Where a tab stop aligns the text after it (up to the next tab or the line end).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TabAlignment {
    /// The text starts at the stop.
    #[default]
    Left,
    /// The text is centred on the stop.
    Center,
    /// The text ends at the stop.
    Right,
    /// The text's decimal character sits at the stop (right-aligned without one).
    Decimal,
}

/// A tab stop, measured from the left edge of the text block.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TabStop {
    pub position: f32,
    pub alignment: TabAlignment,
    /// The character a decimal stop aligns on.
    pub decimal: char,
    /// The character repeated from the tab up to the text after it (dots, dashes, …).
    pub leader: Option<char>,
}

/// Paragraph formatting (a ClarisWorks ruler); every length in points.
#[derive(Debug, Clone, PartialEq)]
pub struct ParagraphFormat {
    pub alignment: Alignment,
    /// Indent of every line from the block's left edge.
    pub left_indent: f32,
    /// Indent from the block's right edge.
    pub right_indent: f32,
    /// Extra indent of the first line, relative to `left_indent` (may be negative).
    pub first_line_indent: f32,
    pub space_before: f32,
    pub space_after: f32,
    /// Line height as a multiple of the font's natural line height.
    pub line_spacing: f32,
    /// A fixed line height in points (ClarisWorks spacing in points); replaces
    /// `line_spacing` when set.
    pub line_height: Option<f32>,
    /// Explicit tab stops, sorted by position.
    pub tabs: Vec<TabStop>,
    /// Distance between default tab stops after the explicit ones.
    pub default_tab_interval: f32,
}

impl Default for ParagraphFormat {
    fn default() -> Self {
        ParagraphFormat {
            alignment: Alignment::Left,
            left_indent: 0.0,
            right_indent: 0.0,
            first_line_indent: 0.0,
            space_before: 0.0,
            space_after: 0.0,
            line_spacing: 1.0,
            line_height: None,
            tabs: Vec::new(),
            default_tab_interval: 36.0,
        }
    }
}

/// One paragraph: its runs, its ruler, and whether it starts a new page.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Paragraph {
    pub runs: Vec<StyledText>,
    pub format: ParagraphFormat,
    pub page_break_before: bool,
    /// Starts after a column or section break: a body flowing through linked frames
    /// continues in the next frame (single-column flow ignores it).
    pub column_break_before: bool,
    /// Style for an empty paragraph's line height (the style at its position).
    pub empty_style: TextStyle,
    /// The section this paragraph starts, when it starts one.
    pub section: Option<SectionStart>,
    /// Where AppleWorks' saved layout starts a page or column in this paragraph (ADR 0029).
    pub stored: StoredBreak,
}

/// A paragraph piece cut at a column start AppleWorks saved with the body text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct StoredBreak {
    /// Saved columns (or pages) that start at this piece: layout moves on before it. More
    /// than one when AppleWorks left the columns before it empty.
    pub columns: u16,
    /// The paragraph goes on in the next piece: its last line is not the paragraph's last.
    pub continues: bool,
    /// The piece comes from a body whose saved column layout is known (even one column).
    pub saved_layout: bool,
}

impl StoredBreak {
    /// Whether a saved column starts at this piece.
    #[must_use]
    pub fn starts_column(&self) -> bool {
        self.columns > 0
    }
}

/// How a text section lays out the paragraphs from its first one on.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SectionStart {
    /// Left edge (from the content area's left) and width of each column, in points.
    pub columns: Vec<(f32, f32)>,
    /// The section starts on a new page (else below what the page holds).
    pub new_page: bool,
}
