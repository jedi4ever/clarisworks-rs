//! AppleWorks 6 tables drawn where their graphics object sits (`clarisworks::Aw6Table`,
//! `docs/format/aw6-tables.md`): each cell's fill (its style's graphic style), the border
//! segments (their style's line colour and width; 1-point black when the style does not
//! resolve, as libmwaw sends them) and each cell's text, laid out in the cell box inset by
//! 2 points (the inset of the cell text box AppleWorks stored for cell A1 in every sample).

use super::frame_items::text_room;
use super::text_runs::frame_paragraphs;
use crate::inline_object::InlineTextBox;
use crate::model::{Rect, RenderItem, ShapeGeometry, ShapeItem};
use crate::style::Rgb;
use clarisworks::{Aw6Table, Document, Encoding};

/// Inset of a cell's text from the cell's edges, in points.
const TEXT_INSET: f32 = 2.0;

/// Fills and border lines of `table`, its top-left corner at `corner`.
#[must_use]
pub fn table_items(doc: &Document, table: &Aw6Table, corner: (f32, f32)) -> Vec<RenderItem> {
    let mut items = Vec::new();
    for cell in &table.cells {
        let Some(fill) = cell.style.and_then(|s| doc.cell_fill(s)) else {
            continue;
        };
        let [top, left, bottom, right] = cell.bounds;
        let rect = Rect {
            x: corner.0 + left,
            y: corner.1 + top,
            width: right - left,
            height: bottom - top,
        };
        items.push(shape(ShapeGeometry::Rectangle(rect), Some(rgb(fill)), None, 0.0));
    }
    for border in &table.borders {
        let stroke = border.style.map_or(Some((Rgb::BLACK, 1.0)), |s| line_of(doc, s));
        let Some((colour, width)) = stroke else {
            continue;
        };
        let at = |(x, y): (f32, f32)| (corner.0 + x, corner.1 + y);
        let geometry = ShapeGeometry::Line {
            from: at(border.from),
            to: at(border.to),
        };
        items.push(shape(geometry, None, Some(colour), width));
    }
    items
}

/// The text boxes of the cells that have text.
#[must_use]
pub fn table_text_boxes(
    doc: &Document,
    table: &Aw6Table,
    corner: (f32, f32),
    encoding: Encoding,
) -> Vec<InlineTextBox> {
    table
        .cells
        .iter()
        .filter_map(|cell| {
            let frame = doc
                .text_frames
                .iter()
                .find(|f| Some(f.zone_id) == cell.text_zone)?;
            let [top, left, bottom, right] = cell.bounds;
            let rect = Rect {
                x: corner.0 + left + TEXT_INSET,
                y: corner.1 + top + TEXT_INSET,
                width: (right - left - 2.0 * TEXT_INSET).max(1.0),
                height: (bottom - top - 2.0 * TEXT_INSET).max(1.0),
            };
            Some(InlineTextBox {
                rect: text_room(rect),
                paragraphs: frame_paragraphs(doc, frame, encoding),
            })
        })
        .collect()
}

/// The line colour and width a border's style gives; `None` when it draws no line.
fn line_of(doc: &Document, style: i16) -> Option<(Rgb, f32)> {
    let graphic = doc
        .styles
        .style(style)
        .and_then(|s| usize::try_from(s.graphic_id).ok())
        .and_then(|g| doc.styles.graphics.get(g));
    match graphic {
        Some(g) => g
            .line(doc.header.generation)
            .map(|c| (rgb(c), f32::from(g.line_width))),
        None => Some((Rgb::BLACK, 1.0)),
    }
}

fn rgb(colour: clarisworks::Rgb) -> Rgb {
    Rgb {
        red: colour.r,
        green: colour.g,
        blue: colour.b,
    }
}

fn shape(geometry: ShapeGeometry, fill: Option<Rgb>, stroke: Option<Rgb>, stroke_width: f32) -> RenderItem {
    RenderItem::Shape(ShapeItem {
        geometry,
        fill,
        stroke,
        stroke_width,
        gradient: None,
        fill_pattern: None,
        stroke_pattern: None,
        rotation: None,
    })
}
