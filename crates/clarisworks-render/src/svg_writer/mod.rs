//! One SVG document per laid-out page (what `cwk svg` writes): the third writer of the layout
//! model, beside the PDF and HTML writers, so all three draw the same pages (ADR 0049).
//! Shapes and table grids are the HTML writer's SVG elements, text is one `<text>` per
//! segment spread to its laid-out width ([`text`]), pictures are `data:` URIs at full
//! resolution, table cells and cut pages are clipped. Units are points. Decisions: ADRs
//! 0018, 0037, 0049.
//!
//! ```
//! use clarisworks::{parse_with, Limits};
//!
//! let bytes = include_bytes!("../../../clarisworks/tests/fixtures/hello.cwk");
//! let doc = parse_with(bytes, &Limits::default())?;
//! let pages = clarisworks_render::render_svg(&doc, doc.detect_encoding());
//! assert_eq!(pages.len(), 1);
//! assert!(pages[0].starts_with("<svg xmlns=\"http://www.w3.org/2000/svg\""));
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

mod items;
mod text;

use crate::html_writer::escape::num;
use crate::html_writer::image::HtmlImages;
use crate::html_writer::svg::{grid_element, shape_element};
use crate::model::{Rect, RenderItem, RenderPage};
use crate::{build_pages_with_options, RenderOptions};
use clarisworks::{Document, Encoding};
use std::fmt::Write;

/// Every laid-out page of `doc` as an SVG document, in page order (page `n` at index
/// `n - 1`): the pages [`crate::render_pdf`] and [`crate::render_html`] draw. Empty only when
/// the bundled fonts fail to parse (tested, so never in a release build).
#[must_use]
pub fn render_svg(doc: &Document, encoding: Encoding) -> Vec<String> {
    render_svg_with(doc, encoding, &RenderOptions::default())
}

/// Like [`render_svg`], with `options` (the moment date and time fields show).
#[must_use]
pub fn render_svg_with(doc: &Document, encoding: Encoding, options: &RenderOptions) -> Vec<String> {
    let scale = crate::metadata::print_scale(doc).map_or(1.0, |s| s.0);
    build_pages_with_options(doc, encoding, options).map_or_else(
        |_| Vec::new(),
        |pages| {
            (pages.iter())
                .map(|page| write_svg_page(page, scale, HtmlImages::Original))
                .collect()
        },
    )
}

/// Writes laid-out pages as SVG documents, one per page, at their own size.
#[must_use]
pub fn write_svg(pages: &[RenderPage]) -> Vec<String> {
    (pages.iter())
        .map(|page| write_svg_page(page, 1.0, HtmlImages::Original))
        .collect()
}

/// One laid-out page as an SVG document (units: points), `scale` times its size on the
/// sheet (Reduce or Enlarge, as the PDF prints it, from [`crate::DocumentInfo`]'s
/// `print_scale`), pictures encoded as `images` says: [`HtmlImages::FitToFrame`] for
/// on-screen thumbnails only (the web viewer's page grid, ADR 0060).
#[must_use]
pub fn write_svg_page(page: &RenderPage, scale: f32, images: HtmlImages) -> String {
    let view = Rect {
        x: 0.0,
        y: 0.0,
        width: page.size.width,
        height: page.size.height,
    };
    write_svg_part(page, scale, images, view)
}

/// The part `view` of a laid-out page as an SVG document of that size (units: points),
/// pictures at full resolution: one clip-art library entry cut from its page (ADR 0073).
#[must_use]
pub(crate) fn write_svg_view(page: &RenderPage, view: Rect) -> String {
    write_svg_part(page, 1.0, HtmlImages::Original, view)
}

fn write_svg_part(page: &RenderPage, scale: f32, images: HtmlImages, view: Rect) -> String {
    let (x, y, w, h) = (num(view.x), num(view.y), num(view.width), num(view.height));
    let (sheet_w, sheet_h) = (num(view.width * scale), num(view.height * scale));
    let at = if x == "0" && y == "0" {
        String::new()
    } else {
        format!(" x=\"{x}\" y=\"{y}\"")
    };
    let mut out = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{sheet_w}pt\" height=\"{sheet_h}pt\" viewBox=\"{x} {y} {w} {h}\">\n\
         <rect{at} width=\"{w}\" height=\"{h}\" fill=\"#ffffff\"/>\n"
    );
    let mut clips = items::ClipIds::default();
    // A page that shows only part of itself cuts its items to that part.
    if let Some(rect) = page.clip {
        let id = clips.define(&mut out, rect);
        let _ = write!(out, "<g clip-path=\"url(#{id})\">");
    }
    for item in &page.items {
        match item {
            RenderItem::Shape(shape) => out.extend(shape_element(shape)),
            RenderItem::TextBlock(block) => text::write_block(&mut out, block),
            RenderItem::Image(image) => items::write_image(&mut out, image, images),
            RenderItem::Table(table) => {
                out.extend(grid_element(table));
                for (index, cell) in table.cells.iter().enumerate() {
                    match table.clips.get(index) {
                        Some(rect) => {
                            let id = clips.define(&mut out, *rect);
                            let _ = write!(out, "<g clip-path=\"url(#{id})\">");
                            text::write_block(&mut out, cell);
                            out.push_str("</g>");
                        }
                        None => text::write_block(&mut out, cell),
                    }
                }
            }
        }
        out.push('\n');
    }
    if page.clip.is_some() {
        out.push_str("</g>\n");
    }
    out.push_str("</svg>\n");
    out
}

#[cfg(test)]
#[path = "mod_test.rs"]
mod tests;

#[cfg(test)]
#[path = "page_items_test.rs"]
mod page_item_tests;
