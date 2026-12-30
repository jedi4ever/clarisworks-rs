//! One SVG document per page from [`Document::layout`] (what `cwk svg` writes): shapes with
//! their line and fill style, text frames with their text (wrapped by an estimated glyph
//! width, one font size per frame), pictures as embedded PNG ([`crate::picture_png`]).
//! Text frames and pictures turn with their object (pictures also mirror). Painting,
//! spreadsheet and other zone frames are drawn as labelled placeholders. Units are
//! points. This is a quick view of the page's objects, not the laid-out page of
//! [`crate::render_pdf`] / [`crate::render_html`]. Decisions: ADRs 0014, 0037.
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

mod shapes;
mod text;

use crate::html_writer::image::base64;
use crate::png_export::picture_png;
use clarisworks::{Document, Encoding, ObjectKind, PageLayout, PlacedObject};
use std::fmt::Write;
use text::TextFlow;

/// Every page of `doc.layout()` as an SVG document, in page order (page `n` at index
/// `n - 1`). Text frames linked across pages continue where the previous frame stopped. A
/// picture that does not decode is drawn as a placeholder, never as a black box.
#[must_use]
pub fn render_svg(doc: &Document, encoding: Encoding) -> Vec<String> {
    let mut flow = TextFlow::new(doc, encoding);
    doc.layout()
        .iter()
        .map(|page| page_svg(doc, page, &mut flow))
        .collect()
}

/// One page as an SVG document (units: points).
fn page_svg(doc: &Document, page: &PageLayout, flow: &mut TextFlow) -> String {
    let (w, h) = (page.width, page.height);
    let mut out = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w}pt\" height=\"{h}pt\" viewBox=\"0 0 {w} {h}\">\n\
         <rect width=\"{w}\" height=\"{h}\" fill=\"#ffffff\"/>\n"
    );
    for placed in &page.objects {
        draw(doc, placed, flow, &mut out);
    }
    out.push_str("</svg>\n");
    out
}

fn draw(doc: &Document, placed: &PlacedObject, flow: &mut TextFlow, out: &mut String) {
    let b = placed.bounds;
    match &placed.object.kind {
        ObjectKind::TextFrame { zone_id, link_index } => {
            // A turned frame turns its box and text together.
            let turn = shapes::rotation(placed);
            if !turn.is_empty() {
                let _ = writeln!(out, "<g{turn}>");
            }
            shapes::frame_background(placed, out);
            flow.draw(*zone_id, *link_index, b, out);
            if !turn.is_empty() {
                out.push_str("</g>\n");
            }
        }
        ObjectKind::Picture { data_offset } | ObjectKind::QuickTime { data_offset } => {
            let picture = data_offset.and_then(|at| doc.pictures.iter().find(|p| p.offset == at));
            match picture.map(picture_png) {
                Some(Ok(png)) => {
                    let _ = writeln!(
                        out,
                        "<image x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" preserveAspectRatio=\"none\"{} \
                         href=\"data:image/png;base64,{}\"/>",
                        b.left,
                        b.top,
                        b.width(),
                        b.height(),
                        picture_transform(placed),
                        base64(&png)
                    );
                }
                _ => shapes::placeholder(b, "picture", out),
            }
        }
        ObjectKind::Zone { kind, .. } => shapes::placeholder(b, &format!("{kind:?}"), out),
        ObjectKind::Group { .. } => {}
        _ => shapes::shape(placed, out),
    }
}

/// ` transform="…"` turning a picture by its rotation word and mirroring it left to right
/// inside its box when its record says so (`GraphicObject::is_mirrored`).
fn picture_transform(placed: &PlacedObject) -> String {
    let turn = shapes::rotation(placed);
    if !placed.object.is_mirrored() {
        return turn;
    }
    let axis = placed.bounds.left + placed.bounds.right;
    let mirror = format!("translate({axis} 0) scale(-1 1)");
    match turn.strip_suffix('"') {
        Some(rotate) => format!("{rotate} {mirror}\""),
        None => format!(" transform=\"{mirror}\""),
    }
}
