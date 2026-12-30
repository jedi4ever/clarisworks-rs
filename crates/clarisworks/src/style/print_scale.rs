//! Reduce or Enlarge in Page Setup: AppleWorks stores the scaled page as the print
//! record's paper (`rPaper` at 72 dpi: 1224 × 1584 points for 50 % on Letter) and the real
//! sheet in the style record (`TPrStl` `iPageV` × `iPageH`, 1/120 inch). It lays the page out
//! on the scaled paper and prints it shrunk or grown onto the sheet: public teacurran
//! `alice_50%` prints on Letter (`PageSize [612 792]`) with its 1152 × 1468 printable area in
//! the page clip (`gS 0 0 1152 1468 rC`). ADR 0039 addendum, `docs/format/page-setup.md`.

use super::print_info::PrintRecord;

/// Below this difference from 1 a record is taken as unscaled.
const UNSCALED: f32 = 0.01;
/// How far the two sides' scales may differ.
const SIDE_TOLERANCE: f32 = 0.02;
/// The `LaserWriter 8` Reduce or Enlarge range (25 % to 400 %). Public `alice_10%` stores a
/// 10 % page; AppleWorks did not print it scaled (a few full-size words per page), so such
/// records keep the stored sheet.
const SCALE_RANGE: std::ops::RangeInclusive<f32> = 0.25..=4.0;

impl PrintRecord {
    /// The factor from the stored paper to the physical sheet (0.5 for a 50 % reduction),
    /// `None` without a `LaserWriter 8` sheet, for an unscaled record, or when the two sides
    /// do not scale alike (landscape records keep the sheet portrait, so it is turned to
    /// the paper's orientation first).
    #[must_use]
    pub fn print_scale(&self) -> Option<f32> {
        let (width, height) = self.paper_points()?;
        let (sheet_v, sheet_h) = self.sheet?;
        let (mut sheet_w, mut sheet_h) = (f32::from(sheet_h) * 0.6, f32::from(sheet_v) * 0.6);
        if sheet_w <= 0.0 || sheet_h <= 0.0 {
            return None;
        }
        if (width > height) != (sheet_w > sheet_h) {
            std::mem::swap(&mut sheet_w, &mut sheet_h);
        }
        let (across, down) = (sheet_w / width, sheet_h / height);
        let alike = (across - down).abs() <= SIDE_TOLERANCE * across;
        (alike && (across - 1.0).abs() > UNSCALED && SCALE_RANGE.contains(&across)).then_some(across)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Frame;

    fn record(paper: (i16, i16), sheet: Option<(i16, i16)>) -> PrintRecord {
        let frame = |bottom, right| Frame {
            top: 0,
            left: 0,
            bottom,
            right,
        };
        PrintRecord {
            vertical_dpi: 72,
            horizontal_dpi: 72,
            page: frame(paper.0 - 10, paper.1 - 10),
            paper: frame(paper.0, paper.1),
            sheet,
        }
    }

    #[test]
    fn a_reduced_record_scales_onto_its_sheet() {
        // teacurran `alice_50%`: 1224 x 1584 points on Letter (1320 x 1020 / 120 inch).
        let scale = record((1584, 1224), Some((1320, 1020))).print_scale().unwrap();
        assert!((scale - 0.5).abs() < 1e-4);
        // `alice_80%`: 765 x 990 on Letter.
        let scale = record((990, 765), Some((1320, 1020))).print_scale().unwrap();
        assert!((scale - 0.8).abs() < 1e-3);
    }

    #[test]
    fn landscape_records_keep_a_portrait_sheet() {
        assert_eq!(record((612, 792), Some((1320, 1020))).print_scale(), None);
        let scale = record((612 * 2, 792 * 2), Some((1320, 1020)))
            .print_scale()
            .unwrap();
        assert!((scale - 0.5).abs() < 1e-4);
    }

    #[test]
    fn no_scale_without_a_sheet_or_at_full_size() {
        assert_eq!(record((1584, 1224), None).print_scale(), None);
        assert_eq!(record((792, 612), Some((1320, 1020))).print_scale(), None);
        // A4 paper on a Letter sheet scales differently across and down: not a reduction.
        assert_eq!(record((842, 595), Some((1320, 1020))).print_scale(), None);
        // `alice_10%`: outside the driver's 25-400 % range.
        assert_eq!(record((7920, 6120), Some((1320, 1020))).print_scale(), None);
        // A stored sheet without area.
        assert_eq!(record((1584, 1224), Some((0, 1020))).print_scale(), None);
    }
}
