//! The geometry, fill and line of a Word shape (`wps:spPr`) and a text box's contents.
//!
//! The anchor's rectangle is the shape's box; outlines are given relative to it: preset
//! rectangles, ellipses and rounded rectangles, a line as the preset `line` flipped to run
//! corner to corner, polygons as a custom path in EMUs.

use super::context::PartContext;
use super::model::Para;
use super::para_xml::paragraph;
use crate::units::{emu, emu_value, hex};
use crate::xml::Xml;
use clarisworks_render::model::{Rect, ShapeGeometry};
use clarisworks_render::style::Rgb;

/// Writes `wps:spPr`: the box, the outline (`None`: a rectangle), fill and line.
pub fn shape_properties(
    xml: &mut Xml,
    rect: Rect,
    geometry: Option<&ShapeGeometry>,
    fill: Option<Rgb>,
    line: Option<(Rgb, f32)>,
) {
    xml.open("wps:spPr", &[]);
    let (flip_h, flip_v) = match geometry {
        Some(ShapeGeometry::Line { from, to }) => ((to.0 < from.0), (to.1 < from.1)),
        _ => (false, false),
    };
    let mut attrs = Vec::new();
    if flip_h {
        attrs.push(("flipH", "1"));
    }
    if flip_v {
        attrs.push(("flipV", "1"));
    }
    xml.open("a:xfrm", &attrs);
    xml.empty("a:off", &[("x", "0"), ("y", "0")]);
    let (cx, cy) = (emu(rect.width.max(0.0)), emu(rect.height.max(0.0)));
    xml.empty("a:ext", &[("cx", &cx), ("cy", &cy)]).close();
    outline(xml, rect, geometry);
    match fill {
        Some(color) if !matches!(geometry, Some(ShapeGeometry::Line { .. })) => solid(xml, color),
        _ => {
            xml.empty("a:noFill", &[]);
        }
    }
    match line {
        Some((color, width)) => {
            xml.open("a:ln", &[("w", &emu(width.max(0.0)))]);
            solid(xml, color);
            xml.close();
        }
        None => {
            xml.open("a:ln", &[]).empty("a:noFill", &[]).close();
        }
    }
    xml.close();
}

/// Writes a text box's paragraphs (`wps:txbx`) and a body without insets or autofit.
pub fn text_box_body(xml: &mut Xml, paragraphs: &[Para], context: &mut PartContext) {
    xml.open("wps:txbx", &[]).open("w:txbxContent", &[]);
    for para in paragraphs {
        paragraph(xml, para, context, None);
    }
    if paragraphs.is_empty() {
        xml.empty("w:p", &[]);
    }
    xml.close().close();
    xml.open(
        "wps:bodyPr",
        &[
            ("rot", "0"),
            ("vert", "horz"),
            ("wrap", "square"),
            ("lIns", "0"),
            ("tIns", "0"),
            ("rIns", "0"),
            ("bIns", "0"),
            ("anchor", "t"),
            ("anchorCtr", "0"),
        ],
    );
    xml.empty("a:noAutofit", &[]).close();
}

fn outline(xml: &mut Xml, rect: Rect, geometry: Option<&ShapeGeometry>) {
    let preset = |xml: &mut Xml, name: &str| {
        xml.open("a:prstGeom", &[("prst", name)])
            .empty("a:avLst", &[])
            .close();
    };
    match geometry {
        None | Some(ShapeGeometry::Rectangle(_)) => preset(xml, "rect"),
        Some(ShapeGeometry::Oval(_)) => preset(xml, "ellipse"),
        Some(ShapeGeometry::Line { .. }) => preset(xml, "line"),
        Some(ShapeGeometry::RoundRect { radius, .. }) => {
            let side = rect.width.min(rect.height).max(0.01);
            let adjust = (radius / side * 100_000.0).clamp(0.0, 50_000.0).round();
            xml.open("a:prstGeom", &[("prst", "roundRect")])
                .open("a:avLst", &[]);
            xml.empty("a:gd", &[("name", "adj"), ("fmla", &format!("val {adjust}"))]);
            xml.close().close();
        }
        Some(ShapeGeometry::Polyline { points, closed }) => custom_path(xml, rect, points, *closed),
    }
}

fn custom_path(xml: &mut Xml, rect: Rect, points: &[(f32, f32)], closed: bool) {
    let (w, h) = (emu(rect.width.max(0.0)), emu(rect.height.max(0.0)));
    xml.open("a:custGeom", &[]);
    for empty in ["a:avLst", "a:gdLst", "a:ahLst", "a:cxnLst"] {
        xml.empty(empty, &[]);
    }
    xml.empty("a:rect", &[("l", "0"), ("t", "0"), ("r", "r"), ("b", "b")]);
    xml.open("a:pathLst", &[]).open("a:path", &[("w", &w), ("h", &h)]);
    for (index, (x, y)) in points.iter().enumerate() {
        let x = emu_value(x - rect.x).to_string();
        let y = emu_value(y - rect.y).to_string();
        xml.open(if index == 0 { "a:moveTo" } else { "a:lnTo" }, &[]);
        xml.empty("a:pt", &[("x", &x), ("y", &y)]).close();
    }
    if closed {
        xml.empty("a:close", &[]);
    }
    xml.close().close().close();
}

fn solid(xml: &mut Xml, color: Rgb) {
    xml.open("a:solidFill", &[])
        .empty("a:srgbClr", &[("val", &hex(color))])
        .close();
}
