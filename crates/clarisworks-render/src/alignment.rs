//! Paragraph alignment and tab stops (re-exported from [`crate::style`]).

/// Horizontal alignment of a paragraph's lines.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Alignment {
    /// Flush left (the default).
    #[default]
    Left,
    /// Centred.
    Center,
    /// Flush right.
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
    /// Distance from the block's left edge in points.
    pub position: f32,
    /// How text aligns on the stop.
    pub alignment: TabAlignment,
    /// The character a decimal stop aligns on.
    pub decimal: char,
    /// The character repeated from the tab up to the text after it (dots, dashes, …).
    pub leader: Option<char>,
}
