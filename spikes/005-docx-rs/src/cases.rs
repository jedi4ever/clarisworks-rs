//! The five cases as our PDF page (reference) and our DOCX writer's model.

use crate::Case;
use clarisworks_office::docx::model::{
    AnchorKind, Anchored, Block, Cell, DocxDocument, Para, Piece, Picture, Row, Section, ShapeSpec, Table,
    TextBoxSpec,
};
use clarisworks_render::internals::fonts::FontSet;
use clarisworks_render::internals::layout::lay_out_block;
use clarisworks_render::model::{
    ImageItem, PageSize, Rect, RenderItem, RenderPage, RgbaImage, ShapeGeometry, ShapeItem, TableItem,
};
use clarisworks_render::style::{Paragraph, ParagraphFormat, Rgb, StyledText, TabAlignment, TabStop, TextStyle};

const CONTENT: Rect = Rect { x: 72.0, y: 72.0, width: 468.0, height: 648.0 };
const GREY: Rgb = Rgb { red: 221, green: 221, blue: 221 };
/// Row height of case 5: a 12 pt line needs more than 14 pt, and layout drops a line that
/// does not fit its cell (the first spike run used 14 pt and lost every cell's text).
const ROW: f32 = 18.0;
const RED: Rgb = Rgb { red: 255, green: 0, blue: 0 };

fn paragraph(text: &str, format: &ParagraphFormat) -> Paragraph {
    Paragraph {
        runs: vec![StyledText::plain(text, TextStyle::default())],
        format: format.clone(),
        ..Paragraph::default()
    }
}

fn para(text: &str, format: &ParagraphFormat) -> Para {
    Para {
        runs: vec![Piece::Text(text.into(), TextStyle::default())],
        format: format.clone(),
        ..Para::default()
    }
}

fn page(items: Vec<RenderItem>) -> RenderPage {
    RenderPage { size: PageSize { width: 612.0, height: 792.0 }, items, clip: None }
}

fn document(blocks: Vec<Block>) -> DocxDocument {
    DocxDocument { sections: vec![Section { new_page: true, blocks, ..Section::default() }], ..DocxDocument::default() }
}

fn flow(fonts: &FontSet, name: &'static str, texts: &[&str], format: &ParagraphFormat) -> Case {
    let paragraphs: Vec<Paragraph> = texts.iter().map(|t| paragraph(t, format)).collect();
    let block = lay_out_block(CONTENT, &paragraphs, fonts);
    let blocks = texts.iter().map(|t| Block::Paragraph(para(t, format))).collect();
    Case { name, reference: page(vec![RenderItem::TextBlock(block)]), ours: document(blocks) }
}

/// Case 1: a hanging indent with a tab stop; case 2: exact line spacing with space around.
#[must_use]
pub fn text_cases(fonts: &FontSet) -> Vec<Case> {
    let hanging = ParagraphFormat {
        left_indent: 144.0,
        first_line_indent: -72.0,
        tabs: vec![TabStop { position: 144.0, alignment: TabAlignment::Left, decimal: '.', leader: None }],
        space_after: 6.0,
        ..ParagraphFormat::default()
    };
    let exact = ParagraphFormat { line_height: Some(18.0), space_before: 10.0, space_after: 6.0, ..ParagraphFormat::default() };
    let long = "Exact line spacing of eighteen points, ten points before and six after each paragraph, \
        so every baseline lands on the same place in Word as in the PDF, line after line after line.";
    vec![
        flow(
            fonts,
            "1-hanging-indent",
            &[
                "1.\tA hanging indent: the number sits at the first line's indent, the text at the tab stop, \
                 and every wrapped line lines up under the text, not under the number.",
                "2.\tA second item, to show that the indent and the tab stop repeat from paragraph to paragraph.",
            ],
            &hanging,
        ),
        flow(fonts, "2-exact-spacing", &[long, long], &exact),
    ]
}

/// Case 3: a text box over a shape; case 4: a picture anchored on the page.
#[must_use]
pub fn placed_cases(fonts: &FontSet) -> Vec<Case> {
    let shape_rect = Rect { x: 180.0, y: 280.0, width: 240.0, height: 140.0 };
    let box_rect = Rect { x: 200.0, y: 300.0, width: 200.0, height: 100.0 };
    let words = "A text box over a shape, at an exact place on the page, its text wrapping inside the box.";
    let text_block = lay_out_block(box_rect, &[paragraph(words, &ParagraphFormat::default())], fonts);
    let shape = ShapeItem {
        geometry: ShapeGeometry::Rectangle(shape_rect),
        fill: Some(GREY),
        stroke: Some(Rgb::BLACK),
        stroke_width: 1.0,
        gradient: None,
        fill_pattern: None,
        stroke_pattern: None,
        rotation: None,
    };
    let anchor = Para {
        anchored: vec![
            Anchored {
                rect: shape_rect,
                behind: false,
                kind: AnchorKind::Shape(ShapeSpec {
                    geometry: ShapeGeometry::Rectangle(shape_rect),
                    fill: Some(GREY),
                    line: Some((Rgb::BLACK, 1.0)),
                }),
            },
            Anchored {
                rect: box_rect,
                behind: false,
                kind: AnchorKind::TextBox(TextBoxSpec {
                    paragraphs: vec![para(words, &ParagraphFormat::default())],
                    fill: None,
                    line: None,
                }),
            },
        ],
        ..Para::default()
    };
    let picture_rect = Rect { x: 300.0, y: 500.0, width: 100.0, height: 50.0 };
    let red = RgbaImage { width: 100, height: 50, pixels: [255, 0, 0, 255].repeat(5000), jpeg: None, pdf: None };
    let png = clarisworks_render::encode_png(&red).expect("png");
    let body = "Body text; the red picture below is anchored to the page, not to this line.";
    let body_block = lay_out_block(CONTENT, &[paragraph(body, &ParagraphFormat::default())], fonts);
    let mut with_picture = para(body, &ParagraphFormat::default());
    with_picture.anchored.push(Anchored {
        rect: picture_rect,
        behind: false,
        kind: AnchorKind::Picture(Picture { bytes: png, jpeg: false, width: 100.0, height: 50.0 }),
    });
    let _ = RED;
    vec![
        Case {
            name: "3-text-box-over-shape",
            reference: page(vec![RenderItem::Shape(shape), RenderItem::TextBlock(text_block)]),
            ours: document(vec![Block::Paragraph(anchor)]),
        },
        Case {
            name: "4-anchored-picture",
            reference: page(vec![
                RenderItem::TextBlock(body_block),
                RenderItem::Image(ImageItem { rect: picture_rect, image: red, rotation: None, mirrored: false }),
            ]),
            ours: document(vec![Block::Paragraph(with_picture)]),
        },
    ]
}

/// Case 5: a table between two paragraphs.
#[must_use]
pub fn table_case(fonts: &FontSet) -> Case {
    let plain = ParagraphFormat::default();
    let before = lay_out_block(CONTENT, &[paragraph("Before the table.", &plain)], fonts);
    let top = before.lines.last().map_or(86.0, |l| l.baseline + 3.0);
    let widths = [100.0, 150.0, 200.0];
    let texts = [["Item", "Quantity", "Note"], ["Apples", "12", "Red ones"], ["Pears", "7", "Ripe"]];
    let mut cells = Vec::new();
    for (row, line) in texts.iter().enumerate() {
        let mut x = CONTENT.x;
        for (column, text) in line.iter().enumerate() {
            let rect = Rect { x: x + 1.45, y: top + ROW * row as f32, width: widths[column] - 2.9, height: ROW };
            cells.push(lay_out_block(rect, &[paragraph(text, &plain)], fonts));
            x += widths[column];
        }
    }
    let table_rect = Rect { x: CONTENT.x, y: top, width: 450.0, height: 3.0 * ROW };
    let after_rect = Rect { y: top + 3.0 * ROW, ..CONTENT };
    let after = lay_out_block(after_rect, &[paragraph("After the table.", &plain)], fonts);
    let item = TableItem {
        rect: table_rect,
        column_widths: widths.to_vec(),
        row_heights: vec![ROW; 3],
        cells,
        clips: Vec::new(),
        grid: true,
    };
    let rows = texts
        .iter()
        .map(|line| Row {
            height: Some(ROW),
            cells: line.iter().map(|t| Cell { paragraphs: vec![para(t, &plain)], fill: None, span: 1 }).collect(),
        })
        .collect();
    let table = Table { columns: widths.to_vec(), rows, grid: true, position: None, header_row: false };
    Case {
        name: "5-table-in-text",
        reference: page(vec![RenderItem::TextBlock(before), RenderItem::Table(item), RenderItem::TextBlock(after)]),
        ours: document(vec![
            Block::Paragraph(para("Before the table.", &plain)),
            Block::Table(table),
            Block::Paragraph(para("After the table.", &plain)),
        ]),
    }
}
