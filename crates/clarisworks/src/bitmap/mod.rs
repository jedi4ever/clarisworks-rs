//! Painting bitmaps: `DSET` zones of kind 4 followed by a colour map and the
//! pixel rows. Painting documents hold one; drawings and other documents
//! can hold several (paint frames). Layout: `docs/format/bitmaps.md`.

mod color_map;
mod pixel_layout;
mod zone_header;

use crate::byte_reader::ByteReader;
use crate::Generation;
use color_map::parse_color_map;
use pixel_layout::{choose_depth, row_bytes};
use serde::Serialize;
use zone_header::parse_zone_header;

/// One bitmap, with its pixel rows kept as stored.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Bitmap {
    /// File offset of the `DSET` tag.
    pub offset: usize,
    /// The `DSET` zone holding the bitmap.
    pub zone_id: u16,
    /// Size in pixels (the stored size fields hold two less: a one-pixel border).
    pub width: u32,
    /// Height in pixels (as `width`).
    pub height: u32,
    /// 1, 2, 4 or 8 (indexes into `palette`), 16 (RGB 5-5-5) or 32 (x, R, G, B).
    pub bits_per_pixel: u8,
    /// Bytes per stored row (rows are padded to an even length).
    pub row_bytes: usize,
    /// The colour map as 8-bit RGB, in index order.
    pub palette: Vec<[u8; 3]>,
    /// Raw pixel rows, `row_bytes * height` bytes.
    #[serde(skip)]
    pub pixels: Vec<u8>,
}

/// Every bitmap zone that validates, in file order.
pub fn find_bitmaps(reader: &ByteReader, generation: Generation) -> Vec<Bitmap> {
    reader
        .find_tags(*b"DSET")
        .filter_map(|offset| parse_bitmap(reader, offset, generation))
        .collect()
}

/// Reads zone header, colour map and pixel block at a `DSET` tag.
fn parse_bitmap(reader: &ByteReader, offset: usize, generation: Generation) -> Option<Bitmap> {
    let header = parse_zone_header(reader, offset, generation)?;
    let (palette, data_block) = parse_color_map(reader, header.zone_end)?;
    let data_len = reader.u32_at(data_block)? as usize;
    let pixels = reader.slice(data_block.checked_add(4)?, data_len)?;
    let depth = choose_depth(header.width, header.height, palette.len(), data_len)?;
    Some(Bitmap {
        offset,
        zone_id: header.zone_id,
        width: header.width,
        height: header.height,
        bits_per_pixel: depth,
        row_bytes: row_bytes(header.width, depth)?,
        palette,
        pixels: pixels.to_vec(),
    })
}

impl Bitmap {
    /// The pixels as 8-bit RGBA, row by row, `width * height * 4` bytes.
    /// Pixels the stored rows do not cover come out transparent.
    #[must_use]
    pub fn to_rgba(&self) -> Vec<u8> {
        let width = self.width as usize;
        let mut out = Vec::with_capacity(width * self.height as usize * 4);
        for y in 0..self.height as usize {
            let row = self
                .pixels
                .get(y * self.row_bytes..)
                .and_then(|rest| rest.get(..self.row_bytes))
                .unwrap_or(&[]);
            for x in 0..width {
                out.extend_from_slice(&self.pixel(row, x).unwrap_or([0; 4]));
            }
        }
        out
    }

    fn pixel(&self, row: &[u8], x: usize) -> Option<[u8; 4]> {
        let opaque = |[r, g, b]: [u8; 3]| [r, g, b, 255];
        match self.bits_per_pixel {
            16 => {
                let v = u16::from_be_bytes([*row.get(2 * x)?, *row.get(2 * x + 1)?]);
                Some(opaque([v >> 10, v >> 5, v].map(five_bits_to_eight)))
            }
            32 => {
                let p = row.get(4 * x..4 * x + 4)?;
                Some(opaque([p[1], p[2], p[3]]))
            }
            depth => {
                let bits = usize::from(depth);
                let byte = *row.get(x * bits / 8)?;
                let shift = 8 - bits - (x * bits % 8);
                let index = usize::from(byte >> shift) & ((1 << bits) - 1);
                self.palette.get(index).copied().map(opaque)
            }
        }
    }
}

/// Expands a 5-bit channel (low five bits of `v`) to the full 0–255 range.
fn five_bits_to_eight(v: u16) -> u8 {
    let c = (v & 0x1f) as u8;
    (c << 3) | (c >> 2)
}
