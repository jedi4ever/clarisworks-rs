//! Synthetic painting bitmap zones (`DSET` kind 4) for tests; layout in
//! `docs/format/bitmaps.md`: zone header, then a colour-map block and a
//! pixel-data block.
#![allow(dead_code, clippy::cast_possible_truncation)]

/// Zone size used by every corpus bitmap zone of version 2–6.
const ZONE_SIZE: u32 = 274;
const CHILD_COUNT: u16 = 2;
const CHILD_SIZE: u16 = 22;
const HEADER_SIZE: u16 = 218;

/// What to put in a synthetic bitmap zone.
pub struct BitmapSpec {
    pub zone_id: u16,
    /// Full width and height (the stored fields hold two less).
    pub width: u16,
    pub height: u16,
    /// Colour-map entries as 8-bit RGB (stored as 16-bit channels).
    pub palette: Vec<[u8; 3]>,
    /// The pixel-data block body, rows already padded.
    pub pixels: Vec<u8>,
}

/// The `DSET` zone, without the colour map and pixel blocks.
pub fn bitmap_zone(spec: &BitmapSpec) -> Vec<u8> {
    let mut out = b"DSET".to_vec();
    out.extend_from_slice(&ZONE_SIZE.to_be_bytes());
    out.extend_from_slice(&CHILD_COUNT.to_be_bytes());
    out.extend_from_slice(&[0xff, 0xff, 0, 0]); // two flag words
    out.extend_from_slice(&CHILD_SIZE.to_be_bytes());
    out.extend_from_slice(&HEADER_SIZE.to_be_bytes());
    out.extend_from_slice(&[0, 2]); // flag word
    out.extend_from_slice(&[4, 0]); // zone kind: bitmap
    out.extend_from_slice(&spec.zone_id.to_be_bytes());
    out.resize(88, 0);
    out.extend_from_slice(&(spec.height - 2).to_be_bytes());
    out.extend_from_slice(&(spec.width - 2).to_be_bytes());
    out.resize(8 + ZONE_SIZE as usize, 0);
    out
}

/// The colour-map block: length, an unknown word, highest index, entries.
pub fn color_map(palette: &[[u8; 3]]) -> Vec<u8> {
    if palette.is_empty() {
        return vec![0; 4];
    }
    let mut body = 0x1234u32.to_be_bytes().to_vec();
    body.extend_from_slice(&(palette.len() as u32 - 1).to_be_bytes());
    for (index, rgb) in palette.iter().enumerate() {
        body.extend_from_slice(&(index as u16).to_be_bytes());
        for channel in rgb {
            body.extend_from_slice(&[*channel, *channel]);
        }
    }
    let mut out = (body.len() as u32).to_be_bytes().to_vec();
    out.extend_from_slice(&body);
    out
}

/// Zone, colour map and pixel data, as stored in a document.
pub fn bitmap(spec: &BitmapSpec) -> Vec<u8> {
    let mut out = bitmap_zone(spec);
    out.extend_from_slice(&color_map(&spec.palette));
    out.extend_from_slice(&(spec.pixels.len() as u32).to_be_bytes());
    out.extend_from_slice(&spec.pixels);
    out
}

/// A painting document (generation 6, kind 4) holding the given parts.
pub fn painting(parts: &[Vec<u8>]) -> Vec<u8> {
    let mut out = super::header(6, 4, 512);
    for part in parts {
        out.extend_from_slice(part);
    }
    out
}

/// Black and white, QuickDraw order (index 0 white, 1 black).
pub fn black_and_white() -> Vec<[u8; 3]> {
    vec![[0xff, 0xff, 0xff], [0, 0, 0]]
}
