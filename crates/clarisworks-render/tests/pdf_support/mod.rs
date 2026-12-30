//! Tiny one-page PDF documents written by hand for the QuickTime `'PDF '` picture tests
//! (ADR 0047): krilla cannot write `/Rotate` or a `/CropBox`, so the page dictionary is
//! spelled out and the cross-reference table computed.
// Shared by unit tests (through `#[path]`) and integration tests; not every user needs all.
#![allow(dead_code)]

/// A `width` x `height` point page painted blue with a red 10-point square at its
/// (unrotated) bottom-left corner; `page_keys` go into the page dictionary
/// (`/Rotate 270`, `/CropBox [..]`).
#[must_use]
pub fn square_pdf(width: u32, height: u32, page_keys: &str) -> Vec<u8> {
    let content = format!("0 0 1 rg 0 0 {width} {height} re f 1 0 0 rg 0 0 10 10 re f");
    pdf_with(width, height, page_keys, &content, None)
}

/// A `width` x `height` point page filled by one `pixels_wide` x `pixels_high` grey image.
#[must_use]
pub fn image_pdf(width: u32, height: u32, pixels_wide: u32, pixels_high: u32) -> Vec<u8> {
    let content = format!("q {width} 0 0 {height} 0 0 cm /Im1 Do Q");
    let samples = vec![0x80u8; (pixels_wide * pixels_high) as usize];
    let image = (pixels_wide, pixels_high, samples);
    pdf_with(
        width,
        height,
        "/Resources << /XObject << /Im1 5 0 R >> >>",
        &content,
        Some(image),
    )
}

fn pdf_with(
    width: u32,
    height: u32,
    page_keys: &str,
    content: &str,
    image: Option<(u32, u32, Vec<u8>)>,
) -> Vec<u8> {
    let mut objects: Vec<Vec<u8>> = vec![
        b"<< /Type /Catalog /Pages 2 0 R >>".to_vec(),
        b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_vec(),
        format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {width} {height}] /Contents 4 0 R {page_keys} >>"
        )
        .into_bytes(),
        stream("", content.as_bytes()),
    ];
    if let Some((w, h, samples)) = image {
        let keys = format!("/Type /XObject /Subtype /Image /Width {w} /Height {h} /ColorSpace /DeviceGray /BitsPerComponent 8");
        objects.push(stream(&keys, &samples));
    }
    let mut out = b"%PDF-1.4\n".to_vec();
    let mut offsets = Vec::new();
    for (number, object) in (1..).zip(&objects) {
        offsets.push(out.len());
        out.extend_from_slice(format!("{number} 0 obj\n").as_bytes());
        out.extend_from_slice(object);
        out.extend_from_slice(b"\nendobj\n");
    }
    let xref = out.len();
    let size = objects.len() + 1;
    out.extend_from_slice(format!("xref\n0 {size}\n0000000000 65535 f \n").as_bytes());
    for offset in offsets {
        out.extend_from_slice(format!("{offset:010} 00000 n \n").as_bytes());
    }
    out.extend_from_slice(
        format!("trailer\n<< /Size {size} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n").as_bytes(),
    );
    out
}

fn stream(keys: &str, data: &[u8]) -> Vec<u8> {
    let mut out = format!("<< {keys} /Length {} >>\nstream\n", data.len()).into_bytes();
    out.extend_from_slice(data);
    out.extend_from_slice(b"\nendstream");
    out
}
