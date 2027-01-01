//! Section properties (`w:sectPr`: page size, orientation, margins, columns, header and
//! footer references) and the header, footer and footnote parts.

use super::context::PartContext;
use super::model::{Para, Section};
use super::para_xml::paragraph;
use super::parts::NAMESPACES;
use super::run_xml::run_properties;
use crate::units::twips;
use crate::xml::Xml;
use clarisworks_render::style::TextStyle;

/// The `w:sectPr` of `section`, with the relationship ids of its header and footer.
#[must_use]
pub fn section_properties(section: &Section, header: Option<&str>, footer: Option<&str>) -> String {
    let mut xml = Xml::fragment();
    xml.open("w:sectPr", &[]);
    if let Some(id) = header {
        xml.empty("w:headerReference", &[("w:type", "default"), ("r:id", id)]);
    }
    if let Some(id) = footer {
        xml.empty("w:footerReference", &[("w:type", "default"), ("r:id", id)]);
    }
    let kind = if section.new_page {
        "nextPage"
    } else {
        "continuous"
    };
    xml.empty("w:type", &[("w:val", kind)]);
    let page = section.page;
    let (width, height) = (twips(page.width), twips(page.height));
    let mut size = vec![("w:w", width.as_str()), ("w:h", height.as_str())];
    if page.width > page.height {
        size.push(("w:orient", "landscape"));
    }
    xml.empty("w:pgSz", &size);
    xml.empty(
        "w:pgMar",
        &[
            ("w:top", &twips(page.top)),
            ("w:right", &twips(page.right)),
            ("w:bottom", &twips(page.bottom)),
            ("w:left", &twips(page.left)),
            ("w:header", &twips(page.header)),
            ("w:footer", &twips(page.footer)),
            ("w:gutter", "0"),
        ],
    );
    columns(&mut xml, &section.columns);
    if section.title_page {
        xml.empty("w:titlePg", &[]);
    }
    xml.finish()
}

fn columns(xml: &mut Xml, columns: &[(f32, f32)]) {
    if columns.len() < 2 {
        xml.empty("w:cols", &[("w:space", "720")]);
        return;
    }
    let count = columns.len().to_string();
    xml.open("w:cols", &[("w:num", &count), ("w:equalWidth", "0")]);
    for (index, (left, width)) in columns.iter().enumerate() {
        let next = columns
            .get(index + 1)
            .map_or(0.0, |(l, _)| (l - left - width).max(0.0));
        xml.empty("w:col", &[("w:w", &twips(*width)), ("w:space", &twips(next))]);
    }
    xml.close();
}

/// A header (`w:hdr`) or footer (`w:ftr`) part holding `paragraphs`.
pub fn running_part(root: &'static str, paragraphs: &[Para], context: &mut PartContext) -> String {
    let mut xml = Xml::document();
    xml.open(root, &NAMESPACES);
    for para in paragraphs {
        paragraph(&mut xml, para, context, None);
    }
    if paragraphs.is_empty() {
        xml.empty("w:p", &[]);
    }
    xml.finish()
}

/// `word/footnotes.xml`: the two separators, then each note (ids from 1) starting with its
/// reference mark.
pub fn footnotes_part(notes: &[Vec<Para>], context: &mut PartContext) -> String {
    let mut xml = Xml::document();
    xml.open("w:footnotes", &NAMESPACES);
    for (id, kind, mark) in [
        ("-1", "separator", "w:separator"),
        ("0", "continuationSeparator", "w:continuationSeparator"),
    ] {
        xml.open("w:footnote", &[("w:type", kind), ("w:id", id)]);
        xml.open("w:p", &[])
            .open("w:r", &[])
            .empty(mark, &[])
            .close()
            .close()
            .close();
    }
    for (index, note) in notes.iter().enumerate() {
        xml.open("w:footnote", &[("w:id", &(index + 1).to_string())]);
        let style = note.iter().find_map(first_style).unwrap_or_default();
        for (number, para) in note.iter().enumerate() {
            if number == 0 {
                let mut with_mark = Xml::fragment();
                with_mark.open("w:r", &[]);
                run_properties(&mut with_mark, &style);
                with_mark.empty("w:footnoteRef", &[]).close();
                let mut xml_para = Xml::fragment();
                paragraph(&mut xml_para, para, context, None);
                let written = xml_para.finish();
                xml.raw(&insert_after_properties(&written, &with_mark.finish()));
            } else {
                paragraph(&mut xml, para, context, None);
            }
        }
        if note.is_empty() {
            xml.empty("w:p", &[]);
        }
        xml.close();
    }
    xml.finish()
}

fn first_style(para: &Para) -> Option<TextStyle> {
    para.runs.iter().find_map(|piece| match piece {
        super::model::Piece::Text(_, style) => Some(*style),
        _ => None,
    })
}

/// `paragraph` with `runs` inserted right after its `w:pPr`.
fn insert_after_properties(paragraph: &str, runs: &str) -> String {
    match paragraph.find("</w:pPr>") {
        Some(at) => {
            let split = at + "</w:pPr>".len();
            format!("{}{runs}{}", &paragraph[..split], &paragraph[split..])
        }
        None => paragraph.replacen("<w:p>", &format!("<w:p>{runs}"), 1),
    }
}

#[cfg(test)]
#[path = "section_xml_test.rs"]
mod tests;
