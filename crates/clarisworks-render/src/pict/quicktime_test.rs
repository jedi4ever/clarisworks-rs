//! Synthetic PICTs whose pixels sit in a QuickTime `$8200` opcode.

use super::decode_pict;
use super::quicktime_tiff::decode_uncompressed_tiff;

fn be16(out: &mut Vec<u8>, v: u16) {
    out.extend_from_slice(&v.to_be_bytes());
}
fn be32(out: &mut Vec<u8>, v: u32) {
    out.extend_from_slice(&v.to_be_bytes());
}

/// A big-endian, uncompressed, one-strip RGB TIFF.
pub fn tiff_rgb(width: u16, height: u16, pixels: &[u8]) -> Vec<u8> {
    let mut t = b"MM\x00\x2a".to_vec();
    let ifd_at = 8 + pixels.len();
    be32(&mut t, u32::try_from(ifd_at).unwrap());
    t.extend_from_slice(pixels);
    let bits_at = ifd_at + 2 + 10 * 12 + 4;
    let entries: [(u16, u16, u32, u32); 10] = [
        (256, 3, 1, u32::from(width) << 16),
        (257, 3, 1, u32::from(height) << 16),
        (258, 3, 3, u32::try_from(bits_at).unwrap()),
        (259, 3, 1, 1 << 16),
        (262, 3, 1, 2 << 16),
        (273, 4, 1, 8),
        (277, 3, 1, 3 << 16),
        (278, 3, 1, u32::from(height) << 16),
        (279, 4, 1, u32::try_from(pixels.len()).unwrap()),
        (284, 3, 1, 1 << 16),
    ];
    be16(&mut t, 10);
    for (tag, kind, count, value) in entries {
        be16(&mut t, tag);
        be16(&mut t, kind);
        be32(&mut t, count);
        be32(&mut t, value);
    }
    be32(&mut t, 0);
    for _ in 0..3 {
        be16(&mut t, 8);
    }
    t
}

/// A version 2 PICT holding one `$8200` (`CompressedQuickTime`) image with the
/// given codec and image data (Inside Macintosh: QuickTime, ch. 3).
pub fn quicktime_pict(width: u16, height: u16, codec: [u8; 4], depth: u16, data: &[u8]) -> Vec<u8> {
    let mut p = Vec::new();
    for v in [0, 0, 0, height, width] {
        be16(&mut p, v); // size word + frame
    }
    p.extend_from_slice(&[0x00, 0x11, 0x02, 0xff, 0x0c, 0x00]);
    p.extend_from_slice(&[0xff, 0xfe, 0, 0, 0, 0x48, 0, 0, 0, 0x48, 0, 0]);
    for v in [0, 0, height, width, 0, 0] {
        be16(&mut p, v);
    }
    let mut body = Vec::new();
    be16(&mut body, 0); // version
    for v in [0x0001_0000, 0, 0, 0, 0x0001_0000, 0, 0, 0, 0x4000_0000] {
        be32(&mut body, v); // identity matrix
    }
    be32(&mut body, 0); // matte size
    body.extend_from_slice(&[0; 8]); // matte rect
    be16(&mut body, 64); // transfer mode: dither copy
    for v in [0, 0, height, width] {
        be16(&mut body, v); // source rect
    }
    be32(&mut body, 0); // accuracy
    be32(&mut body, 0); // mask region size
    be32(&mut body, 86); // image description size
    body.extend_from_slice(&codec);
    body.extend_from_slice(&[0; 8]); // reserved, data reference index
    body.extend_from_slice(&[0; 4]); // version, revision
    body.extend_from_slice(b"appl");
    body.extend_from_slice(&[0; 8]); // temporal, spatial quality
    be16(&mut body, width);
    be16(&mut body, height);
    be32(&mut body, 0x0048_0000);
    be32(&mut body, 0x0048_0000);
    be32(&mut body, u32::try_from(data.len()).unwrap());
    be16(&mut body, 1); // frame count
    body.extend_from_slice(&[0; 32]); // name
    be16(&mut body, depth);
    be16(&mut body, 0xffff); // no colour table
    body.extend_from_slice(data);
    be16(&mut p, 0x8200);
    be32(&mut p, u32::try_from(body.len()).unwrap());
    p.extend_from_slice(&body);
    if p.len() % 2 == 1 {
        p.push(0);
    }
    be16(&mut p, 0x00ff);
    p
}

/// A little-endian, uncompressed, 8-bit palette TIFF with a two-colour
/// map (index 0 black, index 1 orange).
pub fn tiff_palette(width: u16, height: u16, indexes: &[u8]) -> Vec<u8> {
    let le16 = |t: &mut Vec<u8>, v: u16| t.extend_from_slice(&v.to_le_bytes());
    let le32 = |t: &mut Vec<u8>, v: u32| t.extend_from_slice(&v.to_le_bytes());
    let mut t = b"II\x2a\x00".to_vec();
    let map_at = 8 + indexes.len();
    let ifd_at = map_at + 768 * 2;
    le32(&mut t, u32::try_from(ifd_at).unwrap());
    t.extend_from_slice(indexes);
    for channel in [0xffff_u16, 0x8000, 0] {
        le16(&mut t, 0);
        le16(&mut t, channel);
        t.extend_from_slice(&[0; 254 * 2]);
    }
    let entries: [(u16, u16, u32, u32); 9] = [
        (256, 3, 1, u32::from(width)),
        (257, 3, 1, u32::from(height)),
        (258, 3, 1, 8),
        (259, 3, 1, 1),
        (262, 3, 1, 3),
        (273, 4, 1, 8),
        (277, 3, 1, 1),
        (279, 4, 1, u32::try_from(indexes.len()).unwrap()),
        (320, 3, 768, u32::try_from(map_at).unwrap()),
    ];
    le16(&mut t, 9);
    for (tag, kind, count, value) in entries {
        le16(&mut t, tag);
        le16(&mut t, kind);
        le32(&mut t, count);
        le32(&mut t, value);
    }
    le32(&mut t, 0);
    t
}

#[test]
fn decodes_a_palette_tiff() {
    let image = decode_uncompressed_tiff(&tiff_palette(2, 1, &[1, 0])).unwrap();
    assert_eq!(image.rgba, vec![255, 128, 0, 255, 0, 0, 0, 255]);
}

/// Offset of the value of IFD entry `index` in a [`tiff_palette`] of `pixels` pixels.
fn entry_value(pixels: usize, index: usize) -> usize {
    8 + pixels + 768 * 2 + 2 + 12 * index + 8
}

#[test]
fn photometric_one_is_grey_from_black() {
    let mut grey = tiff_palette(2, 1, &[200, 0]);
    grey[entry_value(2, 4)] = 1; // PhotometricInterpretation 1: 0 is black
    let image = decode_uncompressed_tiff(&grey).unwrap();
    assert_eq!(image.rgba, vec![200, 200, 200, 255, 0, 0, 0, 255]);
}

#[test]
fn refuses_other_magic_and_field_types_it_does_not_read() {
    let mut other = tiff_palette(2, 1, &[1, 0]);
    other[..4].copy_from_slice(b"GIF8");
    assert!(decode_uncompressed_tiff(&other).is_none());
    // ImageWidth stored as a RATIONAL (type 5).
    let mut rational = tiff_palette(2, 1, &[1, 0]);
    rational[entry_value(2, 0) - 6] = 5;
    assert!(decode_uncompressed_tiff(&rational).is_none());
    // Photometric 2 (RGB) with one sample per pixel has no palette and is not RGB.
    let mut neither = tiff_palette(2, 1, &[1, 0]);
    neither[entry_value(2, 4)] = 2;
    assert!(decode_uncompressed_tiff(&neither).is_none());
}

const RED_GREEN_BLUE_WHITE: [u8; 12] = [255, 0, 0, 0, 255, 0, 0, 0, 255, 255, 255, 255];

#[test]
fn decodes_an_uncompressed_rgb_tiff() {
    let image = decode_uncompressed_tiff(&tiff_rgb(2, 2, &RED_GREEN_BLUE_WHITE)).unwrap();
    assert_eq!((image.width, image.height), (2, 2));
    assert_eq!(&image.rgba[..8], &[255, 0, 0, 255, 0, 255, 0, 255]);
}

#[test]
fn quicktime_tiff_pictures_keep_their_colours() {
    let tiff = tiff_rgb(2, 2, &RED_GREEN_BLUE_WHITE);
    let image = decode_pict(&quicktime_pict(2, 2, *b"tiff", 24, &tiff)).unwrap();
    assert_eq!((image.width, image.height), (2, 2));
    let pixel = |i: usize| &image.pixels[i * 4..i * 4 + 3];
    assert_eq!(
        [pixel(0), pixel(1), pixel(2), pixel(3)],
        [&[255, 0, 0][..], &[0, 255, 0], &[0, 0, 255], &[255, 255, 255]]
    );
}

#[test]
fn truncated_tiffs_never_panic() {
    let tiff = tiff_rgb(2, 2, &RED_GREEN_BLUE_WHITE);
    for len in 0..tiff.len() {
        let _ = decode_uncompressed_tiff(&tiff[..len]);
    }
    let pict = quicktime_pict(2, 2, *b"tiff", 24, &tiff);
    for len in 0..pict.len() {
        let _ = decode_pict(&pict[..len]);
    }
}
