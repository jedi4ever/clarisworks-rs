//! QuickTime `'PDF '` pictures: the `QTIM` payload is a whole PDF document (AppleWorks 6 on
//! Mac OS X stores pasted PDF graphics this way). It is kept as it is: the PDF writer embeds
//! its first page as a vector form `XObject` (ADR 0030), the other outputs draw it as pixels
//! (`rasterize_pdf`, ADR 0047); the light grey stand-in pixel is what they show when it does
//! not draw.

use crate::model::RgbaImage;
use krilla::pdf::Pdf;
use std::sync::Arc;

/// Colour of the stand-in pixel (HTML, Markdown).
const STAND_IN: [u8; 4] = [0xe8, 0xe8, 0xe8, 0xff];

/// The picture for a `'PDF '` payload: `None` unless it starts with `%PDF-`, parses and
/// has a page.
#[must_use]
pub fn pdf_picture(data: &[u8]) -> Option<RgbaImage> {
    if !data.starts_with(b"%PDF-") {
        return None;
    }
    let pdf = Pdf::new(data.to_vec()).ok()?;
    if pdf.pages().is_empty() {
        return None;
    }
    Some(RgbaImage {
        width: 1,
        height: 1,
        pixels: STAND_IN.to_vec(),
        jpeg: None,
        pdf: Some(Arc::new(data.to_vec())),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A one-page PDF with a filled square, written by krilla.
    pub fn square_pdf() -> Vec<u8> {
        let mut document = krilla::Document::new();
        let mut page = document.start_page_with(krilla::page::PageSettings::from_wh(20.0, 10.0).unwrap());
        let mut surface = page.surface();
        let mut path = krilla::geom::PathBuilder::new();
        path.push_rect(krilla::geom::Rect::from_xywh(2.0, 2.0, 6.0, 6.0).unwrap());
        surface.draw_path(&path.finish().unwrap());
        surface.finish();
        page.finish();
        document.finish().unwrap()
    }

    #[test]
    fn a_pdf_payload_is_kept_with_a_stand_in_pixel() {
        let data = square_pdf();
        let image = pdf_picture(&data).expect("a PDF picture");
        assert_eq!(image.pdf.as_deref(), Some(&data));
        assert_eq!((image.width, image.height, image.pixels.len()), (1, 1, 4));
    }

    #[test]
    fn other_payloads_are_refused() {
        assert_eq!(pdf_picture(b"%PDF-1.4 but nothing else"), None);
        assert_eq!(pdf_picture(b"GIF89a"), None);
        let data = square_pdf();
        for cut in [10, data.len() / 2] {
            // Truncated documents either still parse (hayro rebuilds the xref) or are refused;
            // they never panic.
            let _ = pdf_picture(&data[..cut]);
        }
    }
}
