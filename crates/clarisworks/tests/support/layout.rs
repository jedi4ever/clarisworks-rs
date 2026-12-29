//! Builders for reading-order and layout tests: text frames with tokens.
#![allow(dead_code, clippy::cast_possible_truncation)]

use crate::support::{text_frame, TextFrameSpec};

/// Text type nibbles (high nibble of the text-type byte).
pub const FRAME: u8 = 0x80;
pub const FOOTNOTE: u8 = 0x60;
pub const HEADER: u8 = 0x20;

/// A text zone with id `zone_id`, position nibble `text_type`, and `text` (NUL added).
pub fn text_zone(generation: u8, zone_id: u16, text_type: u8, text: &[u8]) -> Vec<u8> {
    let mut with_nul = text.to_vec();
    with_nul.push(0);
    let leaked: &'static [u8] = Box::leak(with_nul.into_boxed_slice());
    let mut spec = TextFrameSpec::main(generation, vec![leaked]);
    spec.zone_id = zone_id;
    spec.text_type = text_type;
    text_frame(&spec)
}

/// Replaces the empty token block of a built text zone with `tokens`
/// (character position, kind word, zone id); 32-byte entries (36 in generation 6).
pub fn with_tokens(zone: &[u8], generation: u8, tokens: &[(u32, i16, u16)]) -> Vec<u8> {
    let size = u32::from_be_bytes([zone[4], zone[5], zone[6], zone[7]]) as usize;
    let fonts_at = 8 + size + 4;
    let fonts_len = u32::from_be_bytes([
        zone[fonts_at],
        zone[fonts_at + 1],
        zone[fonts_at + 2],
        zone[fonts_at + 3],
    ]);
    let tokens_at = fonts_at + 4 + fonts_len as usize;
    let entry = if generation >= 6 { 36 } else { 32 };
    let mut block = ((tokens.len() * entry) as u32).to_be_bytes().to_vec();
    for &(position, kind, zone_id) in tokens {
        let start = block.len();
        block.extend_from_slice(&position.to_be_bytes());
        block.extend_from_slice(&kind.to_be_bytes());
        block.extend_from_slice(&[0, 0]);
        block.extend_from_slice(&zone_id.to_be_bytes());
        block.resize(start + entry, 0);
    }
    let mut out = zone[..tokens_at].to_vec();
    out.extend_from_slice(&block);
    out.extend_from_slice(&zone[tokens_at + 4..]);
    out
}
