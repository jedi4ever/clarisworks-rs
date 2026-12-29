//! Compares page size and margins with libmwaw's first page span
//! (`corpus/oracle-pages/<source>/<file>.txt`, from `make page-oracle`).
//!
//! libmwaw does not output the stored values: it takes v5 margins from the
//! print record (top/left = paper offset capped at 14 pt, the rest added to
//! right/bottom) and cuts 50 pt from the right and bottom margins
//! (`ClarisWksDocument::readPrintInfo`, getFinalPageSpan). The comparison
//! applies the same steps to our model; see `docs/format/page-setup.md`.

use clarisworks::{parse, Generation, PageSetup};
use std::path::Path;

/// Width, height, margins top, left, bottom, right in points.
pub type PageValues = [f32; 6];

pub struct PageResult {
    pub name: String,
    pub ours: Option<PageValues>,
    pub oracle: PageValues,
}

impl PageResult {
    pub fn matches(&self) -> bool {
        self.ours
            .is_some_and(|ours| ours.iter().zip(self.oracle).all(|(a, b)| (a - b).abs() < 0.6))
    }
}

/// `None` when the corpus has no page oracle yet.
pub fn compare_all(root: &Path, names: &[String]) -> Option<Vec<PageResult>> {
    let dir = root.join("oracle-pages");
    if !dir.is_dir() {
        return None;
    }
    let results = names
        .iter()
        .filter_map(|name| {
            let text = std::fs::read_to_string(dir.join(format!("{name}.txt"))).ok()?;
            let oracle = parse_line(&text)?;
            let ours = std::fs::read(root.join("files").join(name))
                .ok()
                .and_then(|bytes| parse(&bytes).ok())
                .and_then(|doc| {
                    doc.page
                        .as_ref()
                        .and_then(|page| libmwaw_view(page, doc.header.generation))
                });
            Some(PageResult {
                name: name.clone(),
                ours,
                oracle,
            })
        })
        .collect();
    Some(results)
}

fn parse_line(text: &str) -> Option<PageValues> {
    let values: Vec<f32> = text.split_whitespace().filter_map(|v| v.parse().ok()).collect();
    values.try_into().ok()
}

const LIBMWAW_CUT: f32 = 50.0;
const PAPER_OFFSET_CAP: f32 = 14.0;

/// What libmwaw would print for this page setup.
fn libmwaw_view(page: &PageSetup, generation: Generation) -> Option<PageValues> {
    let cut = |v: f32| (v - LIBMWAW_CUT).max(0.0);
    if generation != Generation::ClarisWorks5 {
        let m = page.margins;
        return Some([
            page.width_pt,
            page.height_pt,
            m.top,
            m.left,
            cut(m.bottom),
            cut(m.right),
        ]);
    }
    let print = page.print?;
    let sx = 72.0 / f32::from(print.horizontal_dpi);
    let sy = 72.0 / f32::from(print.vertical_dpi);
    let (paper, area) = (print.paper, print.page);
    let paper_h = f32::from(paper.bottom - paper.top) * sy;
    let paper_w = f32::from(paper.right - paper.left) * sx;
    let top = -f32::from(paper.top) * sy;
    let left = -f32::from(paper.left) * sx;
    let bottom = paper_h - f32::from(area.bottom) * sy;
    let right = paper_w - f32::from(area.right) * sx;
    let shift_y = (top - PAPER_OFFSET_CAP).max(0.0);
    let shift_x = (left - PAPER_OFFSET_CAP).max(0.0);
    Some([
        paper_w,
        paper_h,
        top - shift_y,
        left - shift_x,
        cut(bottom + shift_y),
        cut(right + shift_x),
    ])
}
