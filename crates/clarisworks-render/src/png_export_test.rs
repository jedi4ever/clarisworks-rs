use super::*;
use clarisworks::{Frame, PictureFormat, PictureKind, QuickTimeImage};

fn decoded(png_bytes: &[u8]) -> (u32, u32, png::ColorType, Vec<u8>) {
    let mut reader = png::Decoder::new(std::io::Cursor::new(png_bytes))
        .read_info()
        .unwrap();
    let mut pixels = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut pixels).unwrap();
    pixels.truncate(info.buffer_size());
    (info.width, info.height, info.color_type, pixels)
}

fn image(width: u32, height: u32, pixels: Vec<u8>) -> RgbaImage {
    RgbaImage {
        width,
        height,
        pixels,
        jpeg: None,
        pdf: None,
    }
}

#[test]
fn encodes_every_pixel_as_8_bit_rgba() {
    let pixels = vec![1, 2, 3, 255, 4, 5, 6, 128];
    let png_bytes = encode_png(&image(2, 1, pixels.clone())).unwrap();
    assert!(png_bytes.starts_with(b"\x89PNG\r\n\x1a\n"));
    assert_eq!(decoded(&png_bytes), (2, 1, png::ColorType::Rgba, pixels));
}

#[test]
fn refuses_pixels_that_do_not_match_the_size() {
    let error = encode_png(&image(2, 2, vec![0; 4])).unwrap_err();
    assert!(matches!(error, RenderError::Png(_)), "{error:?}");
}

#[test]
fn a_picture_without_a_decoder_is_an_error_not_a_black_box() {
    let picture = Picture {
        offset: 0x40,
        kind: PictureKind::Embedded,
        format: PictureFormat::QuickTimeRecord,
        version: 0,
        frame: Frame {
            top: 0,
            left: 0,
            bottom: 2,
            right: 3,
        },
        quicktime: Some(QuickTimeImage {
            codec: "smc ".into(),
            width: 3,
            height: 2,
            depth: None,
            payload: 16..16,
        }),
        data: b"QTIM\0\x01\0\x01smc \0\0\0\0".to_vec(),
    };
    assert_eq!(picture_png(&picture), Err(RenderError::UndecodablePicture));
    assert_eq!(
        RenderError::UndecodablePicture.to_string(),
        "the picture could not be decoded"
    );
}

#[test]
fn a_pict_becomes_the_png_of_its_decoded_pixels() {
    let rgba = [200u8, 0, 0, 255].repeat(6);
    let file = oxideav_pict::encode_rgba8(3, 2, &rgba, &oxideav_pict::EncodeOptions::default()).unwrap();
    let picture = Picture {
        offset: 0x40,
        kind: PictureKind::Embedded,
        format: PictureFormat::Pict,
        version: 2,
        frame: Frame {
            top: 0,
            left: 0,
            bottom: 2,
            right: 3,
        },
        quicktime: None,
        data: file[512..].to_vec(),
    };
    let png_bytes = picture_png(&picture).unwrap();
    let pixels = crate::pict::decode_picture(&picture).unwrap().pixels;
    assert_eq!(decoded(&png_bytes), (3, 2, png::ColorType::Rgba, pixels));
}

#[test]
fn a_painting_bitmap_becomes_the_png_of_its_rgba() {
    let bitmap = clarisworks::Bitmap {
        offset: 0,
        zone_id: 2,
        width: 2,
        height: 1,
        bits_per_pixel: 8,
        row_bytes: 2,
        palette: vec![[255, 0, 0], [0, 0, 255]],
        pixels: vec![1, 0],
    };
    let png_bytes = bitmap_png(&bitmap).unwrap();
    assert_eq!(
        decoded(&png_bytes),
        (2, 1, png::ColorType::Rgba, bitmap.to_rgba())
    );
}
