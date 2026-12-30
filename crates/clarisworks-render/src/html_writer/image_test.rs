//! Tests of `image.rs`: data URIs, PNG encoding, original vs screen pictures.

use super::*;

#[test]
fn encodes_base64_like_rfc_4648() {
    for (input, expected) in [
        (&b""[..], ""),
        (b"f", "Zg=="),
        (b"fo", "Zm8="),
        (b"foo", "Zm9v"),
        (b"foob", "Zm9vYg=="),
        (b"fooba", "Zm9vYmE="),
        (b"foobar", "Zm9vYmFy"),
        (&[0xff, 0xfe, 0xfd], "//79"),
    ] {
        assert_eq!(base64(input), expected);
    }
}

#[test]
fn writes_a_png_data_uri() {
    let image = RgbaImage {
        width: 2,
        height: 1,
        pixels: vec![255, 0, 0, 255, 0, 0, 255, 128],
        jpeg: None,
        pdf: None,
    };
    let uri = png_data_uri(&image).unwrap();
    // "\x89PNG\r\n\x1a\n" in base64.
    assert!(uri.starts_with("data:image/png;base64,iVBORw0KGgo"), "{uri}");
}

#[test]
fn refuses_mismatched_pixel_buffers() {
    let image = RgbaImage {
        width: 3,
        height: 3,
        pixels: vec![0; 8],
        jpeg: None,
        pdf: None,
    };
    assert_eq!(png_data_uri(&image), None);
    let empty = RgbaImage {
        width: 0,
        height: 5,
        pixels: vec![],
        jpeg: None,
        pdf: None,
    };
    assert_eq!(png_data_uri(&empty), None);
}

fn photo(jpeg_len: usize) -> RgbaImage {
    RgbaImage {
        width: 400,
        height: 200,
        pixels: vec![200; 400 * 200 * 4],
        jpeg: Some(std::sync::Arc::new(vec![0xff; jpeg_len])),
        pdf: None,
    }
}

fn frame(width: f32, height: f32) -> Rect {
    Rect {
        x: 0.0,
        y: 0.0,
        width,
        height,
    }
}

const SCREEN: HtmlImages = HtmlImages::FitToFrame;

#[test]
fn a_jpeg_much_larger_than_its_frame_becomes_a_small_png_on_screen() {
    let uri = data_uri(&photo(1_000_000), frame(50.0, 25.0), SCREEN).unwrap();
    assert!(uri.starts_with("data:image/png;"), "{}", &uri[..30]);
}

#[test]
fn a_jpeg_that_fits_its_frame_stays_jpeg() {
    let fits = data_uri(&photo(1_000_000), frame(400.0, 200.0), SCREEN).unwrap();
    assert!(fits.starts_with("data:image/jpeg;"));
    let small_file = data_uri(&photo(10_000), frame(50.0, 25.0), SCREEN).unwrap();
    assert!(
        small_file.starts_with("data:image/jpeg;"),
        "the JPEG is already smaller"
    );
}

#[test]
fn original_images_keep_the_stored_jpeg_and_every_pixel() {
    let jpeg = data_uri(&photo(1_000_000), frame(50.0, 25.0), HtmlImages::Original).unwrap();
    assert_eq!(
        jpeg,
        format!("data:image/jpeg;base64,{}", base64(&vec![0xff; 1_000_000]))
    );
    let mut pixels = photo(0);
    pixels.jpeg = None;
    let png = data_uri(&pixels, frame(50.0, 25.0), HtmlImages::Original).unwrap();
    assert_eq!(
        png,
        png_data_uri(&pixels).unwrap(),
        "400 x 200 pixels, not 100 x 50"
    );
}

#[test]
fn turned_and_mirrored_images_get_a_css_transform_about_their_centre() {
    let rect = Rect {
        x: 10.0,
        y: 20.0,
        width: 40.0,
        height: 30.0,
    };
    let image = RgbaImage {
        width: 1,
        height: 1,
        pixels: vec![0; 4],
        jpeg: None,
        pdf: None,
    };
    let mut item = ImageItem {
        rect,
        image,
        rotation: crate::model::Rotation::about(90.0, (30.0, 35.0)),
        mirrored: true,
    };
    assert_eq!(
        transform_style(&item),
        ";transform-origin:20pt 15pt;transform:rotate(-90deg) scaleX(-1)"
    );
    (item.rotation, item.mirrored) = (None, false);
    assert_eq!(transform_style(&item), "");
}
