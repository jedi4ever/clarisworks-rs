mod support;

use clarisworks::parse;
use support::bitmap::{bitmap, black_and_white, painting, BitmapSpec};

fn spec(width: u16, height: u16, palette: Vec<[u8; 3]>, pixels: Vec<u8>) -> BitmapSpec {
    BitmapSpec {
        zone_id: 7,
        width,
        height,
        palette,
        pixels,
    }
}

fn grey_ramp() -> Vec<[u8; 3]> {
    (0..=255u8).map(|v| [v, v, v]).collect()
}

#[test]
fn reads_an_indexed_8_bit_bitmap() {
    let pixels: Vec<u8> = (0..12).collect(); // 4 x 3, rows already even
    let doc = parse(&painting(&[bitmap(&spec(4, 3, grey_ramp(), pixels))])).unwrap();
    assert_eq!(doc.bitmaps.len(), 1);
    let found = &doc.bitmaps[0];
    assert_eq!((found.zone_id, found.width, found.height), (7, 4, 3));
    assert_eq!((found.bits_per_pixel, found.row_bytes), (8, 4));
    assert_eq!(found.palette.len(), 256);
    let rgba = found.to_rgba();
    assert_eq!(rgba.len(), 4 * 3 * 4);
    assert_eq!(&rgba[4 * 5..4 * 6], &[5, 5, 5, 255]);
}

#[test]
fn pads_rows_to_an_even_byte_count() {
    // 3 pixels of 8 bits = 3 bytes, stored as 4.
    let pixels = vec![1, 2, 3, 0, 4, 5, 6, 0, 7, 8, 9, 0];
    let doc = parse(&painting(&[bitmap(&spec(3, 3, grey_ramp(), pixels))])).unwrap();
    let found = &doc.bitmaps[0];
    assert_eq!(found.row_bytes, 4);
    let grey: Vec<u8> = found.to_rgba().chunks(4).map(|p| p[0]).collect();
    assert_eq!(grey, (1..=9).collect::<Vec<u8>>());
}

#[test]
fn reads_one_bit_pixels_through_the_two_colour_map() {
    // 10 pixels = 2 bytes per row: 1010000000 / 0100000001 / 0000000000.
    let pixels = vec![0b1010_0000, 0, 0b0100_0000, 0b0100_0000, 0, 0];
    let doc = parse(&painting(&[bitmap(&spec(10, 3, black_and_white(), pixels))])).unwrap();
    let found = &doc.bitmaps[0];
    assert_eq!(found.bits_per_pixel, 1);
    let black: Vec<bool> = found.to_rgba().chunks(4).map(|p| p[0] == 0).collect();
    let expected: Vec<bool> = "101000000001000000010000000000"
        .chars()
        .map(|c| c == '1')
        .collect();
    assert_eq!(black, expected);
}

#[test]
fn reads_four_bit_pixels() {
    // 3 x 3, 2 bytes per row; depths 1 and 2 would fit too, the map decides.
    let palette: Vec<[u8; 3]> = (0..16u8).map(|v| [v * 16, 0, 0]).collect();
    let pixels = vec![0x12, 0x30, 0xf0, 0x00, 0x00, 0x10];
    let doc = parse(&painting(&[bitmap(&spec(3, 3, palette, pixels))])).unwrap();
    let red: Vec<u8> = doc.bitmaps[0].to_rgba().chunks(4).map(|p| p[0]).collect();
    assert_eq!(red, vec![16, 32, 48, 240, 0, 0, 0, 0, 16]);
}

#[test]
fn reads_16_bit_rgb555_pixels() {
    // first row: white, pure red, pure blue; the rest black
    let mut pixels = vec![0x7f, 0xff, 0x7c, 0x00, 0x00, 0x1f];
    pixels.resize(18, 0);
    let doc = parse(&painting(&[bitmap(&spec(3, 3, black_and_white(), pixels))])).unwrap();
    let found = &doc.bitmaps[0];
    assert_eq!(found.bits_per_pixel, 16);
    let rgba = found.to_rgba();
    assert_eq!(&rgba[..4], &[255, 255, 255, 255]);
    assert_eq!(&rgba[4..8], &[255, 0, 0, 255]);
    assert_eq!(&rgba[8..12], &[0, 0, 255, 255]);
    assert_eq!(&rgba[12..16], &[0, 0, 0, 255]);
}

#[test]
fn reads_32_bit_pixels_ignoring_the_first_byte() {
    let mut pixels = vec![0xff, 0x10, 0x20, 0x30, 0x00, 0xaa, 0xbb, 0xcc];
    pixels.resize(36, 0);
    let doc = parse(&painting(&[bitmap(&spec(3, 3, black_and_white(), pixels))])).unwrap();
    let found = &doc.bitmaps[0];
    assert_eq!(found.bits_per_pixel, 32);
    assert_eq!(
        &found.to_rgba()[..8],
        &[0x10, 0x20, 0x30, 255, 0xaa, 0xbb, 0xcc, 255]
    );
}

#[test]
fn skips_a_bitmap_without_inner_pixels() {
    // stored size fields of zero (a border-only 2 x 2 bitmap) are rejected
    let doc = parse(&painting(&[bitmap(&spec(2, 2, grey_ramp(), vec![0; 4]))])).unwrap();
    assert_eq!(doc.bitmaps, vec![]);
}

#[test]
fn skips_pixel_data_that_fits_no_depth() {
    let doc = parse(&painting(&[bitmap(&spec(4, 3, grey_ramp(), vec![0; 13]))])).unwrap();
    assert_eq!(doc.bitmaps, vec![]);
}

#[test]
fn skips_an_indexed_bitmap_whose_map_has_the_wrong_size() {
    let palette = vec![[0, 0, 0]; 16];
    let doc = parse(&painting(&[bitmap(&spec(4, 3, palette, vec![0; 12]))])).unwrap();
    assert_eq!(doc.bitmaps, vec![]);
}

#[test]
fn skips_a_colour_map_with_out_of_order_entries() {
    let mut bytes = bitmap(&spec(3, 3, black_and_white(), vec![0; 6]));
    let first_entry = 8 + 274 + 4 + 8;
    bytes[first_entry + 1] = 1; // entry 0 claims index 1
    assert_eq!(parse(&painting(&[bytes])).unwrap().bitmaps, vec![]);
}

#[test]
fn skips_a_zone_whose_size_disagrees_with_its_header() {
    let mut bytes = bitmap(&spec(4, 3, grey_ramp(), vec![0; 12]));
    bytes[17] ^= 0x01; // header size field
    assert_eq!(parse(&painting(&[bytes])).unwrap().bitmaps, vec![]);
}

#[test]
fn never_panics_on_truncated_input() {
    let bytes = painting(&[bitmap(&spec(10, 3, black_and_white(), vec![0; 6]))]);
    for len in 0..bytes.len() {
        if let Ok(doc) = parse(&bytes[..len]) {
            doc.bitmaps.iter().for_each(|b| drop(b.to_rgba()));
        }
    }
}
