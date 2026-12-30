//! Writes [`RenderPage`]s as one self-contained HTML document (ADR 0018): the second writer
//! of the layout model, next to the PDF writer, so both show the same layout.
//!
//! Each page is a fixed-size white box (CSS points). Text segments are absolutely placed
//! `<span>`s (real text: selectable, searchable, copyable), images are `data:` URIs (full
//! resolution by default; [`HtmlImages::FitToFrame`] shrinks them for screen display),
//! shapes and table grids are inline SVG. No script, no external fetch: one inline
//! `<style>` and a `Content-Security-Policy` meta tag that allows nothing else, so the file
//! works offline and stays inert even if a document's text tries to inject markup (all
//! text is escaped).

pub(crate) mod escape;
pub(crate) mod image;
mod image_scale;
mod links;
pub(crate) mod svg;
mod svg_gradient;
pub(crate) mod svg_pattern;
mod table_cell;
pub(crate) mod text;
mod vector_run;

use crate::metadata::DocumentInfo;
use crate::model::{RenderItem, RenderPage};
use escape::{escape, num};
pub use image::HtmlImages;
use std::fmt::Write;
use table_cell::write_table_cell;
use vector_run::VectorRun;

/// The policy in the page's `<meta http-equiv>`; servers should send the same header.
pub const HTML_CONTENT_SECURITY_POLICY: &str = "default-src 'none'; img-src data:; style-src 'unsafe-inline'";

/// Page boxes, the baseline strut (see `text.rs`) and the font stacks. The Liberation
/// fonts the PDF uses are metric-compatible with Times New Roman, Arial and Courier New, so
/// those stand in when Liberation is not installed.
const STYLE: &str = "body{margin:0;padding:16pt 0;background:#e6e6e6}\
.page{position:relative;overflow:hidden;background:#fff;margin:0 auto 16pt;\
box-shadow:0 1pt 4pt rgba(0,0,0,.35)}\
.t{position:absolute;line-height:0;white-space:pre;font-kerning:none;font-variant-ligatures:none}\
.t::after{content:\"\";display:inline-block;height:1em}\
.serif{font-family:\"Liberation Serif\",\"Times New Roman\",Tinos,Times,serif}\
.sans{font-family:\"Liberation Sans\",Arial,Arimo,Helvetica,sans-serif}\
.mono{font-family:\"Liberation Mono\",\"Courier New\",Cousine,Courier,monospace}\
.b{font-weight:bold}.i{font-style:italic}\
.g{position:absolute;left:0;top:0;overflow:visible;pointer-events:none}\
.p{position:absolute}.sc{position:absolute;left:0;top:0;transform-origin:0 0}.pc{position:absolute;left:0;top:0;width:100%;height:100%}\
.clip{position:absolute;overflow:hidden}.clip>.cell{position:absolute}\
@media print{body{padding:0;background:none}.page{margin:0;box-shadow:none;break-after:page}}";

/// Writes `pages` as an HTML document titled "ClarisWorks document".
#[must_use]
pub fn write_html(pages: &[RenderPage]) -> String {
    write_html_titled(pages, "ClarisWorks document")
}

/// Writes `pages` as an HTML document with `title` (escaped) in its `<title>`, pictures at
/// full resolution.
#[must_use]
pub fn write_html_titled(pages: &[RenderPage], title: &str) -> String {
    write_html_with(pages, title, HtmlImages::Original)
}

/// Writes `pages` as an HTML document with `title`, pictures encoded as `images` says.
#[must_use]
pub fn write_html_with(pages: &[RenderPage], title: &str, images: HtmlImages) -> String {
    write_html_with_info(pages, title, &DocumentInfo::default(), images)
}

/// Writes `pages` as an HTML document whose `<head>` carries the document summary: its
/// title (else `fallback_title`) and `author`, `description` and `keywords` meta tags;
/// pictures encoded as `images` says.
#[must_use]
pub fn write_html_with_info(
    pages: &[RenderPage],
    fallback_title: &str,
    info: &DocumentInfo,
    images: HtmlImages,
) -> String {
    let mut out = format!(
        "<!DOCTYPE html>\n<html><head><meta charset=\"utf-8\">\
<meta http-equiv=\"Content-Security-Policy\" content=\"{HTML_CONTENT_SECURITY_POLICY}\">\
<meta name=\"viewport\" content=\"width=device-width\">"
    );
    let meta = [
        ("author", &info.author),
        ("description", &info.description),
        ("keywords", &info.keywords),
    ];
    for (name, value) in meta {
        if let Some(value) = value {
            let _ = write!(out, "<meta name=\"{name}\" content=\"{}\">", escape(value));
        }
    }
    let title = info.title.as_deref().unwrap_or(fallback_title);
    let _ = write!(
        out,
        "<title>{}</title><style>{STYLE}</style></head>\n<body>\n",
        escape(title)
    );
    let mut links = links::HtmlLinks::new(&info.links, pages);
    // Reduce or Enlarge: the page box is the sheet, its content scaled onto it (ADR 0049).
    let scale = info.print_scale.map_or(1.0, |s| s.0);
    for (index, page) in pages.iter().enumerate() {
        write_page(&mut out, page, index + 1, (images, scale), &mut links);
    }
    out.push_str("</body></html>\n");
    out
}

/// One page: a `<section class="page">` with its items in painting order.
fn write_page(
    out: &mut String,
    page: &RenderPage,
    number: usize,
    (images, scale): (HtmlImages, f32),
    links: &mut links::HtmlLinks,
) {
    let _ = write!(
        out,
        "<section class=\"page\" id=\"page-{number}\" aria-label=\"Page {number}\" style=\"width:{}pt;height:{}pt\">",
        num(page.size.width * scale),
        num(page.size.height * scale)
    );
    let scaled = (scale - 1.0).abs() > f32::EPSILON;
    if scaled {
        let _ = write!(
            out,
            "<div class=\"sc\" style=\"width:{}pt;height:{}pt;transform:scale({})\">",
            num(page.size.width),
            num(page.size.height),
            num(scale)
        );
    }
    // A page that shows only part of itself cuts its items in a full-page box.
    if let Some(r) = page.clip {
        let _ = write!(
            out,
            "<div class=\"pc\" style=\"clip-path:inset({}pt {}pt {}pt {}pt)\">",
            num(r.y),
            num(page.size.width - r.right()),
            num(page.size.height - r.bottom()),
            num(r.x)
        );
    }
    let mut vectors = VectorRun::default();
    for item in &page.items {
        match item {
            RenderItem::Shape(shape) => {
                if let Some(element) = svg::shape_element(shape) {
                    vectors.push(out, page.size, &element);
                }
            }
            RenderItem::TextBlock(block) => {
                vectors.close(out);
                text::write_linked_block(out, block, "tb", Some(links));
            }
            RenderItem::Image(image) => {
                vectors.close(out);
                if let Some(uri) = image::data_uri(&image.image, image.rect, images) {
                    let r = image.rect;
                    let _ = write!(
                        out,
                        "<img class=\"p\" alt=\"\" src=\"{uri}\" style=\"left:{}pt;top:{}pt;width:{}pt;height:{}pt{}\">",
                        num(r.x),
                        num(r.y),
                        num(r.width.max(0.0)),
                        num(r.height.max(0.0)),
                        image::transform_style(image)
                    );
                }
            }
            RenderItem::Table(table) => {
                vectors.close(out);
                out.push_str("<div class=\"tbl\">");
                if let Some(grid) = svg::grid_element(table) {
                    vectors.push(out, page.size, &grid);
                    vectors.close(out);
                }
                for (index, cell) in table.cells.iter().enumerate() {
                    write_table_cell(out, cell, table.clips.get(index), links);
                }
                out.push_str("</div>");
            }
        }
    }
    vectors.close(out);
    if page.clip.is_some() {
        out.push_str("</div>");
    }
    if scaled {
        out.push_str("</div>");
    }
    out.push_str("</section>\n");
}

#[cfg(test)]
#[path = "mod_test.rs"]
mod tests;
