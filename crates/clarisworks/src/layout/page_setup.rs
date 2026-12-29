//! Paper size and margins from the document header record
//! (libmwaw `ClarisWksDocument::readDocHeader`; offsets verified on the corpus).
//!
//! The record starts with the word 1, four unknown words, then paper
//! height and width and the top, left, bottom, right margins, all in
//! points. It sits at offset 8 up to generation 4 and at offset 20 in
//! generations 5 and 6 (corpus: holds for 345 of 349 files).

use crate::byte_reader::ByteReader;
use crate::Generation;
use serde::Serialize;

/// Page geometry in points.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct PageSetup {
    pub paper_width: f32,
    pub paper_height: f32,
    pub margin_top: f32,
    pub margin_left: f32,
    pub margin_bottom: f32,
    pub margin_right: f32,
}

impl PageSetup {
    /// Width of the printable area.
    #[must_use]
    pub fn text_width(&self) -> f32 {
        self.paper_width - self.margin_left - self.margin_right
    }

    /// Height of the printable area.
    #[must_use]
    pub fn text_height(&self) -> f32 {
        self.paper_height - self.margin_top - self.margin_bottom
    }

    /// US Letter with half-inch margins, for files without a readable record.
    #[must_use]
    pub fn fallback() -> PageSetup {
        PageSetup {
            paper_width: 612.0,
            paper_height: 792.0,
            margin_top: 36.0,
            margin_left: 36.0,
            margin_bottom: 36.0,
            margin_right: 36.0,
        }
    }
}

/// Reads the record when it validates: marker 1, positive paper size,
/// non-negative margins that leave a printable area.
#[must_use]
pub fn parse_page_setup(bytes: &[u8], generation: Generation) -> Option<PageSetup> {
    let reader = ByteReader::new(bytes);
    let base = match generation {
        Generation::ClarisWorks5 | Generation::AppleWorks6 => 20,
        _ => 8,
    };
    if reader.i16_at(base)? != 1 {
        return None;
    }
    let word = |index: usize| reader.i16_at(base + 10 + 2 * index).map(f32::from);
    let (height, width) = (word(0)?, word(1)?);
    let [top, left, bottom, right] = [word(2)?, word(3)?, word(4)?, word(5)?];
    let valid = height > 0.0
        && width > 0.0
        && [top, left, bottom, right].iter().all(|m| *m >= 0.0)
        && height > top + bottom
        && width > left + right;
    valid.then_some(PageSetup {
        paper_width: width,
        paper_height: height,
        margin_top: top,
        margin_left: left,
        margin_bottom: bottom,
        margin_right: right,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_letter_paper_with_margins() {
        let mut bytes = vec![0u8; 20];
        for v in [1i16, 0, 0, 0, 0, 792, 612, 36, 72, 36, 72] {
            bytes.extend_from_slice(&v.to_be_bytes());
        }
        let setup = parse_page_setup(&bytes, Generation::ClarisWorks5).unwrap();
        assert_eq!((setup.text_width(), setup.text_height()), (468.0, 720.0));
        assert!(parse_page_setup(&bytes, Generation::ClarisWorks4).is_none());
        assert!(parse_page_setup(&bytes[..40], Generation::ClarisWorks5).is_none());
    }
}
