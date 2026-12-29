//! The colour and bundled font family of a run (re-exported from [`crate::style`]).

/// An sRGB colour, 8 bits per channel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Rgb {
    /// Red channel.
    pub red: u8,
    /// Green channel.
    pub green: u8,
    /// Blue channel.
    pub blue: u8,
}

impl Rgb {
    /// Black, the colour of text without a colour attribute.
    pub const BLACK: Rgb = Rgb {
        red: 0,
        green: 0,
        blue: 0,
    };
    /// White, the background of the default patterns.
    pub const WHITE: Rgb = Rgb {
        red: 255,
        green: 255,
        blue: 255,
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
