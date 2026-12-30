//! The sheet AppleWorks prints on: the print record's paper rectangle (`rPaper`).
//!
//! The `DocHeader` page size can be stale: 62 of 800 private AppleWorks 6 documents store
//! A4 there while their print record says US Letter, and AppleWorks printed all 62 on Letter
//! (`%%BeginFeature: *PageSize Letter`), with the text area still the `DocHeader` size minus
//! the margins, placed at the margins from the paper's top-left corner. Evidence and counts:
//! `docs/learnings/emulator.md` ("Paper"), ADR 0039.

use super::page_setup::PageSetup;
use super::print_info::PrintRecord;

/// Largest paper side accepted from a print record (the PDF page limit, 14 400 pt).
const MAX_SIDE: f32 = 14_400.0;

impl PrintRecord {
    /// The paper's width and height in points, `None` when a resolution is not positive or
    /// the size is not sane.
    #[must_use]
    pub fn paper_points(&self) -> Option<(f32, f32)> {
        let (h_dpi, v_dpi) = (f32::from(self.horizontal_dpi), f32::from(self.vertical_dpi));
        if h_dpi <= 0.0 || v_dpi <= 0.0 {
            return None;
        }
        let p = self.paper;
        let width = (f32::from(p.right) - f32::from(p.left)) * 72.0 / h_dpi;
        let height = (f32::from(p.bottom) - f32::from(p.top)) * 72.0 / v_dpi;
        let ok = |v: f32| v > 0.0 && v <= MAX_SIDE;
        (ok(width) && ok(height)).then_some((width, height))
    }
}

impl PageSetup {
    /// The paper the document prints on: the print record's when it validates, else the
    /// `DocHeader` page size. Text area and margins stay those of the `DocHeader`.
    #[must_use]
    pub fn paper_size(&self) -> (f32, f32) {
        self.print
            .as_ref()
            .and_then(PrintRecord::paper_points)
            .unwrap_or((self.width_pt, self.height_pt))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Frame;

    fn a4_setup(print: Option<PrintRecord>) -> PageSetup {
        PageSetup {
            width_pt: 595.0,
            height_pt: 842.0,
            print,
            ..PageSetup::letter()
        }
    }

    fn record(dpi: (i16, i16), paper: (i16, i16, i16, i16)) -> PrintRecord {
        let (top, left, bottom, right) = paper;
        PrintRecord {
            vertical_dpi: dpi.0,
            horizontal_dpi: dpi.1,
            page: Frame {
                top: 0,
                left: 0,
                bottom: 770,
                right: 576,
            },
            paper: Frame {
                top,
                left,
                bottom,
                right,
            },
            sheet: None,
        }
    }

    #[test]
    fn a_letter_print_record_wins_over_an_a4_doc_header() {
        let setup = a4_setup(Some(record((72, 72), (-8, -18, 784, 594))));
        assert_eq!(setup.paper_size(), (612.0, 792.0));
        assert_eq!((setup.text_width(), setup.text_height()), (523.0, 770.0));
    }

    #[test]
    fn the_record_is_scaled_by_its_resolution() {
        let setup = a4_setup(Some(record((144, 144), (-16, -36, 1568, 1188))));
        assert_eq!(setup.paper_size(), (612.0, 792.0));
    }

    #[test]
    fn doc_header_size_without_a_usable_record() {
        assert_eq!(a4_setup(None).paper_size(), (595.0, 842.0));
        let no_dpi = a4_setup(Some(record((0, 72), (-8, -18, 784, 594))));
        assert_eq!(no_dpi.paper_size(), (595.0, 842.0));
        let huge = a4_setup(Some(record((1, 1), (0, 0, 784, 594))));
        assert_eq!(huge.paper_size(), (595.0, 842.0));
    }
}
