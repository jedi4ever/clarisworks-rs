//! The DOCX writer: [`DocxDocument`] → `WordprocessingML` parts → ZIP package (ADR 0078).
//!
//! Hand-written XML (the spike showed `docx-rs` cannot write text boxes or shapes); every
//! part is deterministic, so the same document always gives the same bytes.

mod context;
mod drawing_xml;
pub mod model;
mod para_xml;
mod parts;
mod props_xml;
mod run_xml;
mod section_xml;
mod shape_xml;
mod table_model;
mod table_xml;

pub use model::DocxDocument;
pub use run_xml::font_name;

use crate::package::{zip_parts, Part};
use crate::xml::Xml;
use context::PartContext;
use model::{Block, Para};
use parts::{rel_type, NAMESPACES};

/// The DOCX package of `document`.
///
/// # Errors
///
/// Only a ZIP error, which the fixed part names never cause.
pub fn write_docx(document: &DocxDocument) -> Result<Vec<u8>, zip::result::ZipError> {
    let mut media = Vec::new();
    let mut next_drawing = 1;
    let mut extra: Vec<Part> = Vec::new();
    let mut overrides = vec![
        ("/word/document.xml".to_string(), "document.main"),
        ("/word/styles.xml".to_string(), "styles"),
        ("/word/settings.xml".to_string(), "settings"),
    ];
    // Header and footer parts first: (section index, header file, footer file).
    let mut running: Vec<(Option<String>, Option<String>)> = Vec::new();
    for (index, section) in document.sections.iter().enumerate() {
        let mut names = (None, None);
        for (is_header, paragraphs) in [(true, &section.header), (false, &section.footer)] {
            if paragraphs.is_empty() {
                continue;
            }
            let (root, stem, kind) = if is_header {
                ("w:hdr", "header", "header")
            } else {
                ("w:ftr", "footer", "footer")
            };
            let file = format!("{stem}{}.xml", index + 1);
            let mut context = PartContext::new(std::mem::take(&mut media), next_drawing);
            let xml = section_xml::running_part(root, paragraphs, &mut context);
            extra.push(Part::text(&format!("word/{file}"), xml));
            push_rels(&mut extra, &file, &context);
            (media, next_drawing) = (context.media, context.next_drawing);
            overrides.push((format!("/word/{file}"), kind));
            if is_header {
                names.0 = Some(file);
            } else {
                names.1 = Some(file);
            }
        }
        running.push(names);
    }
    let mut context = PartContext::new(std::mem::take(&mut media), next_drawing);
    context.relate(&rel_type("styles"), "styles.xml");
    context.relate(&rel_type("settings"), "settings.xml");
    let has_notes = !document.footnotes.is_empty();
    if has_notes {
        context.relate(&rel_type("footnotes"), "footnotes.xml");
        overrides.push(("/word/footnotes.xml".to_string(), "footnotes"));
    }
    let body = body_xml(document, &running, &mut context);
    let document_rels = context.rels_xml().unwrap_or_default();
    let mut notes_context = PartContext::new(context.media, context.next_drawing);
    if has_notes {
        let xml = section_xml::footnotes_part(&document.footnotes, &mut notes_context);
        extra.push(Part::text("word/footnotes.xml", xml));
        push_rels(&mut extra, "footnotes.xml", &notes_context);
    }
    let default_tab = first_paragraph(document).map_or(36.0, |p| p.format.default_tab_interval);
    let mut parts = vec![
        Part::text("[Content_Types].xml", parts::content_types(&overrides)),
        Part::text("_rels/.rels", parts::package_rels()),
        Part::text("word/document.xml", body),
        Part::text("word/_rels/document.xml.rels", document_rels),
        Part::text("word/styles.xml", parts::styles()),
        Part::text("word/settings.xml", parts::settings(default_tab, has_notes)),
    ];
    parts.extend(extra);
    for (name, bytes) in notes_context.media {
        parts.push(Part {
            name: format!("word/media/{name}"),
            bytes,
        });
    }
    parts.push(Part::text(
        "docProps/core.xml",
        props_xml::core(&document.properties),
    ));
    parts.push(Part::text("docProps/app.xml", props_xml::app()));
    zip_parts(&parts)
}

fn push_rels(parts: &mut Vec<Part>, file: &str, context: &PartContext) {
    if let Some(rels) = context.rels_xml() {
        parts.push(Part::text(&format!("word/_rels/{file}.rels"), rels));
    }
}

fn body_xml(
    document: &DocxDocument,
    running: &[(Option<String>, Option<String>)],
    context: &mut PartContext,
) -> String {
    let mut xml = Xml::document();
    let mut root = NAMESPACES.to_vec();
    root.push(("mc:Ignorable", "w14"));
    xml.open("w:document", &root).open("w:body", &[]);
    let default_section = [model::Section::default()];
    let sections = if document.sections.is_empty() {
        &default_section[..]
    } else {
        &document.sections
    };
    for (index, section) in sections.iter().enumerate() {
        let (header, footer) = running.get(index).cloned().unwrap_or_default();
        let header_id = header.map(|file| context.relate(&rel_type("header"), &file));
        let footer_id = footer.map(|file| context.relate(&rel_type("footer"), &file));
        let properties = section_xml::section_properties(section, header_id.as_deref(), footer_id.as_deref());
        let last = index + 1 == sections.len();
        let ends_with_paragraph = matches!(section.blocks.last(), Some(Block::Paragraph(_)));
        for (number, block) in section.blocks.iter().enumerate() {
            let closes = !last && ends_with_paragraph && number + 1 == section.blocks.len();
            match block {
                Block::Paragraph(para) => {
                    para_xml::paragraph(&mut xml, para, context, closes.then_some(properties.as_str()));
                }
                Block::Table(table) => table_xml::table(&mut xml, table, context),
            }
        }
        if last {
            xml.raw(&properties);
        } else if !ends_with_paragraph {
            para_xml::paragraph(&mut xml, &Para::default(), context, Some(&properties));
        }
    }
    xml.finish()
}

fn first_paragraph(document: &DocxDocument) -> Option<&Para> {
    document
        .sections
        .iter()
        .flat_map(|s| &s.blocks)
        .find_map(|block| match block {
            Block::Paragraph(para) => Some(para),
            Block::Table(_) => None,
        })
}

#[cfg(test)]
#[path = "mod_test.rs"]
mod tests;
