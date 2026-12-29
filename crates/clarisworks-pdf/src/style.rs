//! Text and paragraph styles, independent of any PDF or font library.

/// An sRGB colour, 8 bits per channel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Rgb {
    pub red: u8,
    pub green: u8,
    pub blue: u8,
}

impl Rgb {
    /// Black, the colour of text without a colour attribute.
    pub const BLACK: Rgb = Rgb {
        red: 0,
        green: 0,
        blue: 0,
    };
}

/// The bundled font family a run is drawn with (ADR 0016).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum FontFamily {
    /// Liberation Serif: Times, New York, Palatino, Bookman and unknown fonts.
    #[default]
    Serif,
    /// Liberation Sans: Helvetica, Geneva, Chicago, Arial.
    Sans,
    /// Liberation Mono: Courier, Monaco.
    Mono,
}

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
        }
    }
}

/// Characters that share one style.
#[derive(Debug, Clone, PartialEq)]
pub struct StyledText {
    pub text: String,
    pub style: TextStyle,
}

/// Horizontal alignment of a paragraph's lines.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Alignment {
    #[default]
    Left,
    Center,
    Right,
    /// Drawn left-aligned for now (no inter-word stretching yet).
    Justify,
}

/// Where a tab stop aligns the text after it. Only `Left` is laid out today.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TabAlignment {
    #[default]
    Left,
    Center,
    Right,
    Decimal,
}

/// A tab stop, measured from the left edge of the text block.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TabStop {
    pub position: f32,
    pub alignment: TabAlignment,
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
    /// Style for an empty paragraph's line height (the style at its position).
    pub empty_style: TextStyle,
}
