use super::*;

#[path = "../../tests/pdf_support/mod.rs"]
mod pdf_support;

use pdf_support::{image_pdf, square_pdf};

/// The RGBA pixel at (`x`, `y`).
fn pixel(image: &RgbaImage, x: u32, y: u32) -> [u8; 4] {
    let at = ((y * image.width + x) * 4) as usize;
    image.pixels[at..at + 4].try_into().unwrap()
}

fn is_red(p: [u8; 4]) -> bool {
    p[0] > 200 && p[1] < 50 && p[2] < 50 && p[3] == 255
}

fn is_blue(p: [u8; 4]) -> bool {
    p[0] < 50 && p[2] > 200 && p[3] == 255
}

#[test]
fn a_page_rotated_270_degrees_is_drawn_upright_with_the_square_at_the_bottom_right() {
    // Poppler draws this page 20 x 40 with the red square at the bottom right.
    let image = rasterize_pdf(&square_pdf(40, 20, "/Rotate 270"), PdfResolution::Full).unwrap();
    assert!(
        image.height > image.width,
        "portrait: {}x{}",
        image.width,
        image.height
    );
    assert_eq!(image.height, image.width * 2);
    let (w, h) = (image.width, image.height);
    assert!(
        is_red(pixel(&image, w - 3, h - 3)),
        "{:?}",
        pixel(&image, w - 3, h - 3)
    );
    for (x, y) in [(2, 2), (w - 3, 2), (2, h - 3)] {
        assert!(
            is_blue(pixel(&image, x, y)),
            "({x}, {y}): {:?}",
            pixel(&image, x, y)
        );
    }
    assert_eq!(image.pdf, None);
    assert_eq!(image.jpeg, None);
}

#[test]
fn a_page_rotated_90_degrees_has_the_square_at_the_top_left() {
    let image = rasterize_pdf(&square_pdf(40, 20, "/Rotate 90"), PdfResolution::Full).unwrap();
    assert!(image.height > image.width);
    assert!(is_red(pixel(&image, 2, 2)));
    assert!(is_blue(pixel(&image, image.width - 3, image.height - 3)));
}

#[test]
fn full_resolution_is_300_dpi_of_the_page() {
    let image = rasterize_pdf(&square_pdf(72, 36, ""), PdfResolution::Full).unwrap();
    assert_eq!((image.width, image.height), (300, 150));
    assert!(
        is_red(pixel(&image, 2, image.height - 3)),
        "unrotated: bottom left"
    );
}

#[test]
fn the_crop_box_is_the_drawn_part_of_the_page() {
    let image = rasterize_pdf(&square_pdf(72, 36, "/CropBox [0 0 36 36]"), PdfResolution::Full).unwrap();
    assert_eq!((image.width, image.height), (150, 150));
}

#[test]
fn full_resolution_keeps_every_pixel_of_a_larger_embedded_image() {
    let image = rasterize_pdf(&image_pdf(10, 5, 200, 100), PdfResolution::Full).unwrap();
    assert_eq!((image.width, image.height), (200, 100));
    assert_eq!(pixel(&image, 100, 50)[3], 255);
}

#[test]
fn a_frame_gets_two_pixels_per_point_whatever_the_page_size() {
    let frame = PdfResolution::Frame {
        width: 50.0,
        height: 100.0,
    };
    let image = rasterize_pdf(&square_pdf(40, 20, "/Rotate 270"), frame).unwrap();
    assert_eq!((image.width, image.height), (100, 200));
}

#[test]
fn the_pixel_cap_bounds_huge_pages() {
    // 14,400 x 14,400 points: 360 Mpx at 300 dpi.
    let image = rasterize_pdf(&square_pdf(14_400, 14_400, ""), PdfResolution::Full).unwrap();
    assert!(u64::from(image.width) * u64::from(image.height) <= u64::from(MAX_PDF_PIXELS));
    assert!(image.width >= 6_000, "{}", image.width);
}

#[test]
fn truncated_and_damaged_documents_never_panic() {
    let data = square_pdf(40, 20, "/Rotate 270");
    for cut in (0..data.len()).step_by(7) {
        if let Some(image) = rasterize_pdf(&data[..cut], PdfResolution::Full) {
            let expected = u64::from(image.width) * u64::from(image.height) * 4;
            assert_eq!(image.pixels.len() as u64, expected);
        }
    }
    let mut flipped = data.clone();
    for at in (9..flipped.len()).step_by(13) {
        flipped[at] ^= 0x5a;
    }
    let _ = rasterize_pdf(&flipped, PdfResolution::Full);
    assert_eq!(rasterize_pdf(b"GIF89a", PdfResolution::Full), None);
}
