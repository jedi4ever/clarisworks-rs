//! Pictures and clip paths of the SVG pages.

use crate::html_writer::escape::num;
use crate::html_writer::image::{data_uri, HtmlImages};
use crate::html_writer::svg_pattern::rotation_attribute;
use crate::model::{ImageItem, Rect};
use std::fmt::Write;

/// Numbers the `<clipPath>`s of one page.
#[derive(Default)]
pub struct ClipIds {
    next: usize,
}

impl ClipIds {
    /// Writes a `<clipPath>` of `rect` and returns its id.
    pub fn define(&mut self, out: &mut String, rect: Rect) -> String {
        self.next += 1;
        let id = format!("c{}", self.next);
        let _ = write!(
            out,
            "<clipPath id=\"{id}\"><rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\"/></clipPath>",
            num(rect.x),
            num(rect.y),
            num(rect.width.max(0.0)),
            num(rect.height.max(0.0))
        );
        id
    }
}

/// A picture scaled into its rectangle, encoded as `images` says (full resolution: the
/// stored JPEG bytes, else PNG), turned and mirrored as the PDF writer draws it; nothing when
/// the pixels do not encode.
pub fn write_image(out: &mut String, item: &ImageItem, images: HtmlImages) {
    let Some(uri) = data_uri(&item.image, item.rect, images) else {
        return;
    };
    let r = item.rect;
    let mut transform = rotation_attribute(item.rotation.as_ref());
    if item.mirrored {
        let mirror = format!("translate({} 0) scale(-1 1)", num(2.0 * r.x + r.width));
        transform = match transform.strip_suffix('"') {
            Some(turn) => format!("{turn} {mirror}\""),
            None => format!(" transform=\"{mirror}\""),
        };
    }
    let _ = write!(
        out,
        "<image x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" preserveAspectRatio=\"none\"{transform} href=\"{uri}\"/>",
        num(r.x),
        num(r.y),
        num(r.width.max(0.0)),
        num(r.height.max(0.0))
    );
}
