//! Text and paragraph styles, independent of any PDF or font library.

pub use crate::alignment::{Alignment, TabAlignment, TabStop};
pub use crate::colour_font::{FontFamily, Rgb};
pub use crate::page_breaks::{SectionStart, StoredBreak};

/// How one run of characters looks.
// The four face flags mirror ClarisWorks' independent face bits; an enum would not fit.
#[allow(clippy::struct_excessive_bools)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TextStyle {
    /// The bundled font family it is drawn with.
    pub family: FontFamily,
    /// Bold.
    pub bold: bool,
    /// Italic.
    pub italic: bool,
    /// Underlined.
    pub underline: bool,
    /// Struck through.
    pub strike_through: bool,
    /// A second underline bar under the first (`underline` is set too).
    pub double_underline: bool,
    /// Hollow letters (QuickDraw outline face).
    pub outline: bool,
    /// Hollow letters over a drop shadow (QuickDraw shadow face).
    pub shadow: bool,
    /// Points added after every character (QuickDraw condense -1, extend +1).
    pub letter_spacing: f32,
    /// Size in points.
    pub size: f32,
    /// Text colour.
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
            double_underline: false,
            outline: false,
            shadow: false,
            letter_spacing: 0.0,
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
    /// The characters.
    pub text: String,
    /// How they look.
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

/// Paragraph formatting (a ClarisWorks ruler); every length in points.
#[derive(Debug, Clone, PartialEq)]
pub struct ParagraphFormat {
    /// Horizontal alignment of the lines.
    pub alignment: Alignment,
    /// Indent of every line from the block's left edge.
    pub left_indent: f32,
    /// Indent from the block's right edge.
    pub right_indent: f32,
    /// Extra indent of the first line, relative to `left_indent` (may be negative).
    pub first_line_indent: f32,
    /// Space above the paragraph.
    pub space_before: f32,
    /// Space below the paragraph.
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
    /// The paragraph's runs in order.
    pub runs: Vec<StyledText>,
    /// The paragraph's ruler.
    pub format: ParagraphFormat,
    /// Starts on a new page (a page break before it).
    pub page_break_before: bool,
    /// Starts after a column or section break: a body flowing through linked frames
    /// continues in the next frame (single-column flow ignores it).
    pub column_break_before: bool,
    /// Style for an empty paragraph's line height (the style at its position).
    pub empty_style: TextStyle,
    /// The style of the paragraph mark (the return ending it), when it has one: it counts
    /// for the height of the paragraph's last line.
    pub mark_style: Option<TextStyle>,
    /// The section this paragraph starts, when it starts one.
    pub section: Option<SectionStart>,
    /// Where AppleWorks' saved layout starts a page or column in this paragraph (ADR 0029).
    pub stored: StoredBreak,
}
