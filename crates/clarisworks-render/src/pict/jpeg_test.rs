//! JPEG QuickTime images: `QTIM` records and `'jpeg'` `$8200` opcodes.

use super::tests::quicktime_pict;
use super::{decode_jpeg, decode_pict, decode_picture};
use clarisworks::{Frame, Picture, PictureFormat, PictureKind, QuickTimeImage};

/// One-component baseline JPEG of at most 8 x 8 pixels whose pixels all equal
/// `128 + dc / 8` (`dc` in 256..512): one 1-bit Huffman code each for DC
/// category 9 and AC end-of-block (ITU T.81).
pub fn tiny_jpeg(width: u16, height: u16, dc: u16) -> Vec<u8> {
    let mut j = vec![0xff, 0xd8, 0xff, 0xdb, 0, 67, 0];
    j.extend_from_slice(&[1; 64]);
    j.extend_from_slice(&[0xff, 0xc0, 0, 11, 8]);
    j.extend_from_slice(&height.to_be_bytes());
    j.extend_from_slice(&width.to_be_bytes());
    j.extend_from_slice(&[1, 1, 0x11, 0]);
    for (class, symbol) in [(0x00, 9), (0x10, 0)] {
        j.extend_from_slice(&[0xff, 0xc4, 0, 20, class, 1]);
        j.extend_from_slice(&[0; 15]);
        j.push(symbol);
    }
    j.extend_from_slice(&[0xff, 0xda, 0, 8, 1, 1, 0, 0, 63, 0]);
    // DC code `0`, the 9 value bits, EOB code `0`, five 1-bits of padding.
    let bits: u16 = (dc << 6) | 0b1_1111;
    j.extend_from_slice(&bits.to_be_bytes());
    j.extend_from_slice(&[0xff, 0xd9]);
    j
}

fn qtim_picture(codec: &str, payload: &[u8]) -> Picture {
    let mut data = b"QTIM\0\x01\0\x01".to_vec();
    data.extend_from_slice(codec.as_bytes());
    data.extend_from_slice(&u32::try_from(payload.len()).unwrap().to_be_bytes());
    data.extend_from_slice(payload);
    Picture {
        offset: 0,
        kind: PictureKind::Embedded,
        format: PictureFormat::QuickTimeRecord,
        version: 0,
        frame: Frame {
            top: 0,
            left: 0,
            bottom: 4,
            right: 6,
        },
        quicktime: Some(QuickTimeImage {
            codec: codec.into(),
            width: 6,
            height: 4,
            depth: None,
            payload: 16..data.len(),
        }),
        data,
    }
}

#[test]
fn decodes_a_jpeg_and_keeps_its_bytes() {
    let jpeg = tiny_jpeg(6, 4, 400);
    let image = decode_jpeg(&jpeg).expect("decoded");
    assert_eq!((image.width, image.height), (6, 4));
    assert!(image
        .pixels
        .chunks(4)
        .all(|p| p[0].abs_diff(178) <= 1 && p[0] == p[2] && p[3] == 255));
    assert_eq!(image.jpeg.as_deref().map(Vec::as_slice), Some(&jpeg[..]));
}

#[test]
fn decodes_qtim_jpeg_records() {
    let image = decode_picture(&qtim_picture("JPG ", &tiny_jpeg(6, 4, 400))).expect("decoded");
    assert_eq!((image.width, image.height), (6, 4));
}

#[test]
fn unknown_codecs_are_not_drawn_black() {
    assert_eq!(decode_picture(&qtim_picture("rle ", &[0; 32])), None);
    let pict = quicktime_pict(2, 2, *b"rle ", 24, &[0; 12]);
    assert_eq!(
        decode_picture(&pict_picture(&pict, "rle ")),
        None,
        "a PICT whose image has no decoder"
    );
}

#[test]
fn jpeg_quicktime_picts_keep_their_grey() {
    let pict = quicktime_pict(8, 8, *b"jpeg", 24, &tiny_jpeg(8, 8, 400));
    let image = decode_pict(&pict).expect("decoded");
    assert_eq!((image.width, image.height), (8, 8));
    assert!(
        image.pixels.chunks(4).all(|p| p[1].abs_diff(178) <= 1),
        "{:?}",
        &image.pixels[..8]
    );
    assert!(decode_picture(&pict_picture(&pict, "jpeg")).is_some());
}

#[test]
fn truncated_jpegs_never_panic() {
    let jpeg = tiny_jpeg(6, 4, 400);
    for len in 0..jpeg.len() {
        let _ = decode_jpeg(&jpeg[..len]);
    }
}

/// `pict` as a parsed picture whose QuickTime image has `codec`.
fn pict_picture(pict: &[u8], codec: &str) -> Picture {
    let mut picture = qtim_picture(codec, &[]);
    picture.format = PictureFormat::Pict;
    picture.version = 2;
    picture.data = pict.to_vec();
    picture
}
