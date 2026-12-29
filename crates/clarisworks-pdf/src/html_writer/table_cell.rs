//! Table cell text, clipped to its cell: an `overflow:hidden` box at the cell's rectangle
//! holding the text block moved back by the box's corner, so the spans keep their page
//! coordinates (as the PDF writer's clip path does).

use super::escape::num;
use super::links::HtmlLinks;
use super::text::write_linked_block;
use crate::model::{Rect, TextBlock};
use std::fmt::Write;

/// Writes one cell's text, inside its clip box when it has one.
pub fn write_table_cell(out: &mut String, cell: &TextBlock, clip: Option<&Rect>, links: &mut HtmlLinks) {
    let Some(clip) = clip else {
        write_linked_block(out, cell, "cell", Some(links));
        return;
    };
    let _ = write!(
        out,
        "<div class=\"clip\" style=\"left:{}pt;top:{}pt;width:{}pt;height:{}pt\">",
        num(clip.x),
        num(clip.y),
        num(clip.width.max(0.0)),
        num(clip.height.max(0.0))
    );
    let mut inner = String::new();
    write_linked_block(&mut inner, cell, "cell", Some(links));
    // `write_linked_block` opens with `<div class="cell">`; give it the offset.
    let moved = format!(
        "<div class=\"cell\" style=\"left:{}pt;top:{}pt\">",
        num(-clip.x),
        num(-clip.y)
    );
    out.push_str(&inner.replacen("<div class=\"cell\">", &moved, 1));
    out.push_str("</div>");
}
