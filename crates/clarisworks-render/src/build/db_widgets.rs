//! How a checkbox or pop-up menu field prints (AppleWorks's PostScript of public
//! `Membership Database`): a checkbox is an 11-point square at the field's top-left corner,
//! crossed when set, with the field's name 16 points right of the box's left edge; a pop-up
//! menu prints the field's name, then its choice in a box with a one-point drop shadow.
//! Both put their text's baseline 10 points below the field's top.

use super::table_cells::cell_paragraph;
use super::table_grid::GridCell;
use crate::layout::{lay_out_block, TextMeasure};
use crate::model::{Rect, RenderItem};
use crate::shape_model::{ShapeGeometry, ShapeItem};
use crate::style::{Rgb, TextStyle};

const BOX: f32 = 11.0;
const LABEL_AFTER_BOX: f32 = 16.0;
const BASELINE: f32 = 10.0;
/// Space between a pop-up's name and its choice, and the choice box's room around the text.
const CHOICE_GAP: f32 = 11.0;
const CHOICE_PADDING: f32 = 3.5;
const CHOICE_ROOM: f32 = 24.0;

fn shape(geometry: ShapeGeometry, fill: Option<Rgb>) -> RenderItem {
    RenderItem::Shape(ShapeItem {
        geometry,
        fill,
        stroke: Some(Rgb::BLACK),
        stroke_width: 1.0,
        gradient: None,
        fill_pattern: None,
        stroke_pattern: None,
        rotation: None,
    })
}

fn line(from: (f32, f32), to: (f32, f32)) -> RenderItem {
    shape(ShapeGeometry::Line { from, to }, None)
}

/// One line of `text` starting at `x` with its baseline at `baseline`.
fn text_at(text: &str, x: f32, baseline: f32, style: TextStyle, measure: &dyn TextMeasure) -> RenderItem {
    let ascent = measure.metrics(&style).ascent;
    let width: f32 = text.chars().map(|c| measure.advance(&style, c)).sum::<f32>() + 1.0;
    let paragraph = cell_paragraph(&GridCell {
        text: text.to_string(),
        style: Some(style),
        ..GridCell::default()
    });
    let rect = Rect {
        x,
        y: baseline - ascent,
        width,
        height: style.size * 2.0,
    };
    RenderItem::TextBlock(lay_out_block(rect, &[paragraph], measure))
}

/// A checkbox field: the box, a cross when `checked`, and the field's `name`.
pub fn checkbox(
    rect: Rect,
    name: &str,
    checked: bool,
    style: TextStyle,
    measure: &dyn TextMeasure,
) -> Vec<RenderItem> {
    let (x, y) = (rect.x + 0.5, rect.y + 0.5);
    let square = Rect {
        x,
        y,
        width: BOX,
        height: BOX,
    };
    let mut items = vec![shape(ShapeGeometry::Rectangle(square), Some(Rgb::WHITE))];
    if checked {
        items.push(line((x, y), (x + BOX, y + BOX)));
        items.push(line((x, y + BOX), (x + BOX, y)));
    }
    items.push(text_at(
        name,
        rect.x + LABEL_AFTER_BOX,
        rect.y + BASELINE,
        style,
        measure,
    ));
    items
}

/// A pop-up menu field: the field's `name`, then `choice` in a shadowed box.
pub fn popup(
    rect: Rect,
    name: &str,
    choice: &str,
    style: TextStyle,
    measure: &dyn TextMeasure,
) -> Vec<RenderItem> {
    let width = |text: &str| text.chars().map(|c| measure.advance(&style, c)).sum::<f32>();
    let baseline = rect.y + BASELINE;
    let choice_x = rect.x + 1.0 + width(name) + CHOICE_GAP;
    let frame = Rect {
        x: choice_x - CHOICE_PADDING,
        y: rect.y + 0.5,
        width: width(choice) + CHOICE_ROOM,
        height: (rect.height - 2.0).max(BOX),
    };
    let (right, bottom) = (frame.x + frame.width + 1.0, frame.y + frame.height + 1.0);
    vec![
        text_at(name, rect.x + 1.0, baseline, style, measure),
        shape(ShapeGeometry::Rectangle(frame), Some(Rgb::WHITE)),
        line((frame.x + 2.0, bottom), (right, bottom)),
        line((right, frame.y + 2.0), (right, bottom)),
        text_at(choice, choice_x, baseline, style, measure),
    ]
}
