//! From a parsed document to the DOCX model: word processing flows (`flow`), drawings,
//! presentations, spreadsheets, paintings and libraries become pages of placed objects
//! (`pages`), databases a table of their records (`db_table`).

mod block_text;
mod cell_text;
mod csv;
mod db_table;
mod flow;
mod flow_anchors;
mod main_chain;
mod page_items;
mod pages;
pub mod raster;
mod running;
mod runs;
mod sheet_table;
mod spread;

use crate::docx::model::{CoreProperties, DocxDocument, PageSpec};
use crate::{OfficeError, OfficeOptions};
use clarisworks::{Document, DocumentKind};
use clarisworks_render::internals::build::{field_clock, hooks, PageGeometry};
use clarisworks_render::internals::fonts::FontSet;
use clarisworks_render::DocumentInfo;

/// The DOCX model of `doc`.
///
/// # Errors
///
/// [`OfficeError::Fonts`] when the bundled fonts fail to load.
pub fn docx_model(doc: &Document, options: &OfficeOptions) -> Result<DocxDocument, OfficeError> {
    let fonts = FontSet::bundled().ok_or(OfficeError::Fonts)?;
    let encoding = options.encoding_for(doc);
    let mut document = field_clock::with_clock(options.now, || match doc.header.kind {
        DocumentKind::Database if doc.main_database().is_some() => db_table::database_document(doc, encoding),
        _ if flow::flows(doc) => flow::flow_document(doc, encoding, &fonts),
        _ => pages::page_document(doc, encoding, options),
    });
    document.properties = properties(doc, options);
    Ok(document)
}

/// Title, author, … from the document's summary, and the conversion moment.
fn properties(doc: &Document, options: &OfficeOptions) -> CoreProperties {
    let info = DocumentInfo::from_document(doc, options.encoding_for(doc));
    let text = |value: Option<String>| value.unwrap_or_default();
    CoreProperties {
        title: text(info.title),
        subject: text(info.category),
        creator: text(info.author),
        keywords: text(info.keywords),
        description: text(info.description),
        version: text(info.version),
        created: options.stamp(),
    }
}

/// The page of `geometry`: the paper, margins around the content area, the header halfway
/// up the top margin and the footer a quarter down the bottom one (as the PDF lays them out,
/// `hooks::header_footer_rects`).
#[must_use]
pub fn page_spec(geometry: &PageGeometry) -> PageSpec {
    let (paper, content) = (geometry.paper, geometry.content);
    let bottom = (paper.height - content.bottom()).max(0.0);
    PageSpec {
        width: paper.width,
        height: paper.height,
        top: content.y.max(0.0),
        right: (paper.width - content.right()).max(0.0),
        bottom,
        left: content.x.max(0.0),
        header: (content.y / 2.0).max(0.0),
        footer: (bottom * 0.75 - 14.0).max(0.0),
    }
}

/// The page geometry of `doc` (the PDF's).
#[must_use]
pub fn geometry(doc: &Document) -> PageGeometry {
    hooks::page_geometry(doc)
}

#[cfg(test)]
#[path = "mod_test.rs"]
mod tests;
