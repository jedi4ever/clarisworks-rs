//! `DrawingML` in the text: pictures in the line (`wp:inline`) and objects at fixed page
//! positions (`wp:anchor`, offsets from the page's top-left corner, no text wrap): pictures,
//! text boxes and shapes (`wps:wsp`, Word 2010 shapes inside `mc:AlternateContent`).

use super::context::PartContext;
use super::model::{AnchorKind, Anchored, Picture};
use super::shape_xml::{shape_properties, text_box_body};
use crate::units::emu;
use crate::xml::Xml;

const PICTURE_URI: &str = "http://schemas.openxmlformats.org/drawingml/2006/picture";
const SHAPE_URI: &str = "http://schemas.microsoft.com/office/word/2010/wordprocessingShape";

/// A picture in the line, as big as the model says.
pub fn inline_picture(xml: &mut Xml, picture: &Picture, context: &mut PartContext) {
    let id = context.drawing_id();
    let rel = context.add_image(&picture.bytes, picture.jpeg);
    let (cx, cy) = (emu(picture.width), emu(picture.height));
    xml.open("w:r", &[]).open("w:drawing", &[]);
    xml.open(
        "wp:inline",
        &[("distT", "0"), ("distB", "0"), ("distL", "0"), ("distR", "0")],
    );
    xml.empty("wp:extent", &[("cx", &cx), ("cy", &cy)]);
    doc_pr(xml, id, "Picture");
    picture_graphic(xml, id, &rel, &cx, &cy);
    xml.close().close().close();
}

/// An object at a fixed place on the page.
pub fn anchored(xml: &mut Xml, object: &Anchored, context: &mut PartContext) {
    let id = context.drawing_id();
    let rect = object.rect;
    let (cx, cy) = (emu(rect.width.max(0.0)), emu(rect.height.max(0.0)));
    let shape = !matches!(object.kind, AnchorKind::Picture(_));
    xml.open("w:r", &[]);
    if shape {
        xml.open("mc:AlternateContent", &[])
            .open("mc:Choice", &[("Requires", "wps")]);
    }
    xml.open("w:drawing", &[]);
    let z = (251_658_240 + id).to_string();
    xml.open(
        "wp:anchor",
        &[
            ("distT", "0"),
            ("distB", "0"),
            ("distL", "0"),
            ("distR", "0"),
            ("simplePos", "0"),
            ("relativeHeight", &z),
            ("behindDoc", if object.behind { "1" } else { "0" }),
            ("locked", "0"),
            ("layoutInCell", "1"),
            ("allowOverlap", "1"),
        ],
    );
    xml.empty("wp:simplePos", &[("x", "0"), ("y", "0")]);
    xml.open("wp:positionH", &[("relativeFrom", "page")])
        .text_element("wp:posOffset", &[], &emu(rect.x))
        .close();
    xml.open("wp:positionV", &[("relativeFrom", "page")])
        .text_element("wp:posOffset", &[], &emu(rect.y))
        .close();
    xml.empty("wp:extent", &[("cx", &cx), ("cy", &cy)]);
    xml.empty(
        "wp:effectExtent",
        &[("l", "0"), ("t", "0"), ("r", "0"), ("b", "0")],
    );
    xml.empty("wp:wrapNone", &[]);
    match &object.kind {
        AnchorKind::Picture(picture) => {
            doc_pr(xml, id, "Picture");
            let rel = context.add_image(&picture.bytes, picture.jpeg);
            picture_graphic(xml, id, &rel, &cx, &cy);
        }
        AnchorKind::TextBox(text_box) => {
            doc_pr(xml, id, "Text Box");
            shape_graphic(xml, |xml| {
                xml.empty("wps:cNvSpPr", &[("txBox", "1")]);
                shape_properties(xml, rect, None, text_box.fill, text_box.line);
                text_box_body(xml, &text_box.paragraphs, context);
            });
        }
        AnchorKind::Shape(spec) => {
            doc_pr(xml, id, "Shape");
            shape_graphic(xml, |xml| {
                xml.empty("wps:cNvSpPr", &[]);
                shape_properties(xml, rect, Some(&spec.geometry), spec.fill, spec.line);
                xml.empty("wps:bodyPr", &[]);
            });
        }
    }
    xml.close().close();
    if shape {
        xml.close().close();
    }
    xml.close();
}

fn doc_pr(xml: &mut Xml, id: u32, kind: &str) {
    let id = id.to_string();
    xml.empty("wp:docPr", &[("id", &id), ("name", &format!("{kind} {id}"))]);
    xml.empty("wp:cNvGraphicFramePr", &[]);
}

fn picture_graphic(xml: &mut Xml, id: u32, rel: &str, cx: &str, cy: &str) {
    let id = id.to_string();
    xml.open("a:graphic", &[]);
    xml.open("a:graphicData", &[("uri", PICTURE_URI)]);
    xml.open("pic:pic", &[]);
    xml.open("pic:nvPicPr", &[])
        .empty("pic:cNvPr", &[("id", &id), ("name", &format!("Image {id}"))])
        .empty("pic:cNvPicPr", &[])
        .close();
    xml.open("pic:blipFill", &[])
        .empty("a:blip", &[("r:embed", rel)])
        .open("a:stretch", &[])
        .empty("a:fillRect", &[])
        .close()
        .close();
    xml.open("pic:spPr", &[]).open("a:xfrm", &[]);
    xml.empty("a:off", &[("x", "0"), ("y", "0")]);
    xml.empty("a:ext", &[("cx", cx), ("cy", cy)]).close();
    xml.open("a:prstGeom", &[("prst", "rect")])
        .empty("a:avLst", &[])
        .close();
    xml.close().close().close().close();
}

fn shape_graphic(xml: &mut Xml, body: impl FnOnce(&mut Xml)) {
    xml.open("a:graphic", &[]);
    xml.open("a:graphicData", &[("uri", SHAPE_URI)]);
    xml.open("wps:wsp", &[]);
    body(xml);
    xml.close().close().close();
}

#[cfg(test)]
#[path = "drawing_xml_test.rs"]
mod tests;
