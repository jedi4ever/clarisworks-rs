//! Builders for reading-order and layout tests: text zones by position nibble.
#![allow(dead_code, clippy::cast_possible_truncation)]

use crate::support::tokens::{token_blocks, TokenSpec};
use crate::support::{text_frame, TextFrameSpec};

/// Text type nibbles (high nibble of the text-type byte).
pub const FRAME: u8 = 0x80;
pub const FOOTNOTE: u8 = 0x60;
pub const HEADER: u8 = 0x20;

/// A text zone with id `zone_id`, position nibble `text_type`, and `text` (NUL added).
pub fn text_zone(generation: u8, zone_id: u16, text_type: u8, text: &[u8]) -> Vec<u8> {
    text_zone_with_tokens(generation, zone_id, text_type, text, &[])
}

/// Like [`text_zone`], with a token block (`support::tokens`).
pub fn text_zone_with_tokens(
    generation: u8,
    zone_id: u16,
    text_type: u8,
    text: &[u8],
    tokens: &[TokenSpec],
) -> Vec<u8> {
    let mut with_nul = text.to_vec();
    with_nul.push(0);
    let leaked: &'static [u8] = Box::leak(with_nul.into_boxed_slice());
    let mut spec = TextFrameSpec::main(generation, vec![leaked]);
    spec.zone_id = zone_id;
    spec.text_type = text_type;
    if !tokens.is_empty() {
        spec.tokens = token_blocks(generation, tokens);
    }
    text_frame(&spec)
}
