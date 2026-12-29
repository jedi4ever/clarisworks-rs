//! `cwk svg`: one SVG per page from `Document::layout()`: shapes with
//! their line and fill style, text frames with their text (wrapped by an
//! estimated glyph width, one font size per frame), pictures as embedded
//! PNG. Painting, spreadsheet and other zone frames are drawn as labelled
//! placeholders. Decisions: ADR 0014.

mod base64;
mod shapes;
mod text;

use crate::image_export::picture_png;
use clarisworks::{Document, Encoding, ObjectKind, PageLayout, PlacedObject};
use std::fmt::Write;
use std::path::Path;
use text::TextFlow;

/// Writes `<stem>-page-<n>.svg` for every page; returns the file names.
pub fn write_pages(
    doc: &Document,
    stem: &str,
    out_dir: &Path,
    encoding: Encoding,
) -> Result<Vec<String>, String> {
    std::fs::create_dir_all(out_dir).map_err(|e| format!("{}: {e}", out_dir.display()))?;
    let mut flow = TextFlow::new(doc, encoding);
    let mut names = Vec::new();
    for page in doc.layout() {
        let name = format!("{stem}-page-{}.svg", page.number);
        let svg = page_svg(doc, &page, &mut flow);
        std::fs::write(out_dir.join(&name), svg).map_err(|e| format!("{name}: {e}"))?;
        names.push(name);
    }
    Ok(names)
}

/// One page as an SVG document (units: points).
pub fn page_svg(doc: &Document, page: &PageLayout, flow: &mut TextFlow) -> String {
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
            shapes::frame_background(placed, out);
            flow.draw(*zone_id, *link_index, b, out);
        }
        ObjectKind::Picture { data_offset } | ObjectKind::QuickTime { data_offset } => {
            let picture = data_offset.and_then(|at| doc.pictures.iter().find(|p| p.offset == at));
            match picture.map(picture_png) {
                Some(Ok(png)) => {
                    let _ = writeln!(
                        out,
                        "<image x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" preserveAspectRatio=\"none\" \
                         href=\"data:image/png;base64,{}\"/>",
                        b.left,
                        b.top,
                        b.width(),
                        b.height(),
                        base64::encode(&png)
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
