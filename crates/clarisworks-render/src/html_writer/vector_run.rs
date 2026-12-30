//! Consecutive shapes share one page-sized `<svg>` overlay.

use super::escape::num;
use crate::model::PageSize;
use std::fmt::Write;

/// Consecutive shapes share one page-sized `<svg>` overlay.
#[derive(Default)]
pub struct VectorRun {
    open: bool,
}

impl VectorRun {
    pub fn push(&mut self, out: &mut String, size: PageSize, element: &str) {
        if !self.open {
            let (width, height) = (num(size.width), num(size.height));
            let _ = write!(
                out,
                "<svg class=\"g\" aria-hidden=\"true\" viewBox=\"0 0 {width} {height}\" style=\"width:{width}pt;height:{height}pt\">"
            );
            self.open = true;
        }
        out.push_str(element);
    }

    pub fn close(&mut self, out: &mut String) {
        if self.open {
            out.push_str("</svg>");
            self.open = false;
        }
    }
}
