//! Documents whose pages are fixed (drawings, presentations, spreadsheets, paintings,
//! clip-art libraries, word processing laid out in frames) as one Word section per page,
//! each page's items placed at their positions (`page_items`): Word keeps our page breaks,
//! page sizes and every object's place, and the text stays editable in text boxes.

use super::page_items::{behind_tables, placed_objects, Placed};
use crate::docx::model::{Block, DocxDocument, PageSpec, Para, Section};
use crate::OfficeOptions;
use clarisworks::{Document, Encoding};
use clarisworks_render::style::ParagraphFormat;
use clarisworks_render::{build_pages_with_options, RenderOptions, RenderPage};

/// Margin of a fixed page: small, so the empty paragraph each page needs stays inside it.
const PAGE_MARGIN: f32 = 18.0;

/// One section per laid-out page of `doc`.
#[must_use]
pub fn page_document(doc: &Document, encoding: Encoding, options: &OfficeOptions) -> DocxDocument {
    let mut render = RenderOptions::default();
    if let Some(now) = options.now {
        render = render.now(now);
    }
    let pages = build_pages_with_options(doc, encoding, &render).unwrap_or_default();
    DocxDocument {
        sections: pages.iter().map(page_section).collect(),
        ..DocxDocument::default()
    }
}

/// One page as a section: floating tables first, then one tiny paragraph carrying the rest;
/// the objects painted before a table are behind the text, so the table shows over them.
#[must_use]
pub fn page_section(page: &RenderPage) -> Section {
    let mut blocks = Vec::new();
    let mut anchor = Para {
        format: ParagraphFormat {
            line_height: Some(1.0),
            ..ParagraphFormat::default()
        },
        ..Para::default()
    };
    let mut placed = placed_objects(&page.items);
    behind_tables(&mut placed);
    for placed in placed {
        match placed {
            Placed::Object(object) => anchor.anchored.push(object),
            Placed::Table(table) => blocks.push(Block::Table(table)),
        }
    }
    blocks.push(Block::Paragraph(anchor));
    Section {
        page: PageSpec {
            width: page.size.width,
            height: page.size.height,
            top: PAGE_MARGIN,
            right: PAGE_MARGIN,
            bottom: PAGE_MARGIN,
            left: PAGE_MARGIN,
            header: 0.0,
            footer: 0.0,
        },
        new_page: true,
        blocks,
        ..Section::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use clarisworks_render::model::{PageSize, Rect, RenderItem, ShapeGeometry, ShapeItem, TableItem};
    use clarisworks_render::style::Rgb;

    #[test]
    fn a_page_becomes_a_section_of_its_size_with_tables_before_the_anchor() {
        let table = TableItem {
            rect: Rect {
                x: 10.0,
                y: 10.0,
                width: 50.0,
                height: 14.0,
            },
            column_widths: vec![50.0],
            row_heights: vec![14.0],
            cells: Vec::new(),
            clips: Vec::new(),
            grid: false,
        };
        let page = RenderPage {
            size: PageSize {
                width: 792.0,
                height: 612.0,
            },
            items: vec![RenderItem::Table(table)],
            clip: None,
        };
        let section = page_section(&page);
        assert!((section.page.width - 792.0).abs() < f32::EPSILON && section.new_page);
        assert!(matches!(section.blocks[0], Block::Table(_)));
        assert!(matches!(section.blocks[1], Block::Paragraph(_)));
    }

    #[test]
    fn a_fill_painted_before_a_table_goes_behind_it() {
        // Car For Sale Sign (public stationery): blue and white fills under a sheet's labels.
        let rect = Rect {
            x: 10.0,
            y: 10.0,
            width: 50.0,
            height: 14.0,
        };
        let fill = RenderItem::Shape(ShapeItem {
            geometry: ShapeGeometry::Rectangle(rect),
            fill: Some(Rgb::BLACK),
            stroke: None,
            stroke_width: 0.0,
            gradient: None,
            fill_pattern: None,
            stroke_pattern: None,
            rotation: None,
        });
        let table = RenderItem::Table(TableItem {
            rect,
            column_widths: vec![50.0],
            row_heights: vec![14.0],
            cells: Vec::new(),
            clips: Vec::new(),
            grid: false,
        });
        let page = RenderPage {
            size: PageSize {
                width: 612.0,
                height: 792.0,
            },
            items: vec![fill.clone(), table, fill],
            clip: None,
        };
        let section = page_section(&page);
        let Some(Block::Paragraph(anchor)) = section.blocks.last() else {
            panic!("the anchor paragraph");
        };
        let behind: Vec<bool> = anchor.anchored.iter().map(|a| a.behind).collect();
        assert_eq!(behind, [true, false], "under the table, then over it");
    }
}
