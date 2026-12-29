//! How text wraps around a graphic object and what fills it (re-exported from the
//! graphics module).

use serde::Serialize;

/// How text flows around the object (low two bits of record byte 1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Wrap {
    /// Text does not wrap (it runs over the object).
    None,
    /// Text wraps around the bounding box.
    Regular,
    /// Text wraps around the shape's outline.
    Irregular,
    /// A wrap value with no known meaning.
    Unknown(u8),
}

/// What fills the object's surface (record byte 1 bits 2.., zone-type bit 0x10).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum FillKind {
    /// Colour plus one of the 64 patterns.
    Pattern,
    /// A wallpaper texture; `fill_pattern` is its index.
    Wallpaper,
    /// A gradient; `fill_pattern` is its index.
    Gradient,
    /// A fill value with no known meaning.
    Unknown(u8),
}
