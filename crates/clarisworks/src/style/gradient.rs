//! Gradient fills. A graphic object whose zone-type byte has bit 0x10 uses
//! its fill pattern byte as a gradient id: ids 0–31 are the application's
//! built-in gradients ([`super::gradient_defaults`]), ids 32 and up are the
//! document's own, stored in a record list of the `STYL` zone:
//!
//! | Offset | Size | Field |
//! |---|---|---|
//! | 0 | 24 | four colours, each three 16-bit channels (r, g, b) |
//! | 24 | 1 | colour count (2–4) |
//! | 25 | 1 | shape: 0 linear, 1 radial, 2 rectangular |
//! | 26 | 2 | angle in degrees (linear) |
//! | 28 | 4 | focus, 16.16 fixed point |
//! | 32 | 8 | centre box in percent: top, left, bottom, right |
//!
//! The list has 40-byte records and a 64-byte header (32 words 0..31).
//! Source: libmwaw `ClarisWksStyleManager::readGradientList`; corpus: 12
//! public files, lists found in every one that uses an id from 32.

use super::record_list::RecordList;
use crate::byte_reader::ByteReader;
use crate::Rgb;
use serde::Serialize;

/// Size of one gradient record.
pub const GRADIENT_RECORD_SIZE: usize = 40;
/// Size of the gradient list header (32 ids).
pub const GRADIENT_HEADER_SIZE: usize = 64;
/// Ids below this are built-in gradients.
pub const BUILT_IN_GRADIENTS: u8 = 32;

/// How colours spread over the shape.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum GradientShape {
    /// Along a line at `angle`.
    Linear,
    /// In circles around the centre box.
    Radial,
    /// In rectangles around the centre box.
    Rectangular,
}

/// One gradient.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Gradient {
    /// Linear, radial or rectangular.
    pub shape: GradientShape,
    /// 2–4 colours; a linear gradient starts with the first, a radial or
    /// rectangular one has the first at the edge and the last at the centre.
    pub colors: Vec<Rgb>,
    /// Degrees, counter-clockwise from left-to-right (90: first colour at the bottom).
    pub angle: i16,
    /// Share of the axis the colours spread over (linear; 1 = all of it).
    pub focus: f32,
    /// Centre box in percent of the shape: top, left, bottom, right.
    pub centre: [i16; 4],
}

impl Gradient {
    /// The centre of the centre box as fractions (x, y) of the shape.
    #[must_use]
    pub fn centre_point(&self) -> (f32, f32) {
        let [top, left, bottom, right] = self.centre.map(f32::from);
        ((left + right) / 200.0, (top + bottom) / 200.0)
    }
}

/// True for the shape of the gradient list: 40-byte records, 64-byte header.
#[must_use]
pub fn is_gradient_list(list: &RecordList) -> bool {
    list.header.len() == GRADIENT_HEADER_SIZE
        && list
            .records
            .first()
            .is_none_or(|r| r.len() == GRADIENT_RECORD_SIZE)
}

/// The document's gradients (ids 32…) in order, up to the first that does not validate.
#[must_use]
pub fn parse_gradient_list(list: &RecordList) -> Vec<Gradient> {
    list.records
        .iter()
        .map_while(|record| parse_gradient(record))
        .collect()
}

/// One gradient record; `None` when the shape or colour count is unknown.
#[must_use]
pub fn parse_gradient(record: &[u8]) -> Option<Gradient> {
    let r = ByteReader::new(record);
    let count = usize::from(r.u8_at(24)?);
    let shape = match r.u8_at(25)? {
        0 => GradientShape::Linear,
        1 => GradientShape::Radial,
        2 => GradientShape::Rectangular,
        _ => return None,
    };
    if !(2..=4).contains(&count) {
        return None;
    }
    let channel = |at: usize| r.u16_at(at).map(|v| v.to_be_bytes()[0]);
    let colors = (0..count)
        .map(|i| {
            Some(Rgb {
                r: channel(i * 6)?,
                g: channel(i * 6 + 2)?,
                b: channel(i * 6 + 4)?,
            })
        })
        .collect::<Option<Vec<_>>>()?;
    // A 16.16 fixed-point value: f32 keeps the precision that matters here.
    #[allow(clippy::cast_precision_loss)]
    let focus = r.i32_at(28)? as f32 / 65536.0;
    Some(Gradient {
        shape,
        colors,
        angle: r.i16_at(26)?,
        focus,
        centre: [r.i16_at(32)?, r.i16_at(34)?, r.i16_at(36)?, r.i16_at(38)?],
    })
}

#[cfg(test)]
#[path = "gradient_test.rs"]
mod tests;
