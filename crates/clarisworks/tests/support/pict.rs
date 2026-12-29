//! Minimal QuickDraw PICT payloads for tests (Inside Macintosh: Imaging With
//! QuickDraw, "Picture Format"): size word, frame rectangle, version opcode,
//! one opcode, end opcode.
#![allow(dead_code, clippy::cast_possible_truncation)]

/// A version 2 picture: `0011 02ff 0c00` header, a 24-byte header record,
/// a short comment opcode, then the `00ff` end opcode.
pub fn pict_v2(width: i16, height: i16) -> Vec<u8> {
    let mut body = Vec::new();
    for v in [0i16, 0, height, width] {
        body.extend_from_slice(&v.to_be_bytes());
    }
    body.extend_from_slice(&[0x00, 0x11, 0x02, 0xff, 0x0c, 0x00]);
    body.extend_from_slice(&[0xff, 0xfe, 0, 0]); // extended version 2 header
    body.extend_from_slice(&[0; 20]);
    body.extend_from_slice(&[0x00, 0xa0, 0x00, 0x82]); // ShortComment
    body.extend_from_slice(&[0x00, 0xff]); // OpEndPic
    with_size_word(&body)
}

/// A version 1 picture: `11 01` header, then the `ff` end opcode.
pub fn pict_v1(width: i16, height: i16) -> Vec<u8> {
    let mut body = Vec::new();
    for v in [0i16, 0, height, width] {
        body.extend_from_slice(&v.to_be_bytes());
    }
    body.extend_from_slice(&[0x11, 0x01, 0xa0, 0x00, 0x82, 0xff]);
    with_size_word(&body)
}

fn with_size_word(body: &[u8]) -> Vec<u8> {
    let size = (body.len() + 2) as u16;
    let mut out = size.to_be_bytes().to_vec();
    out.extend_from_slice(body);
    out
}

/// An embedded picture as stored in a document: 32-bit length, then the picture.
pub fn embedded(pict: &[u8]) -> Vec<u8> {
    let mut out = (pict.len() as u32).to_be_bytes().to_vec();
    out.extend_from_slice(pict);
    out
}

/// A saved preview: `SNAP` entry body = zero byte, 32-bit length, picture,
/// preceded by the entry's own 32-bit length (length + 5).
pub fn preview(pict: &[u8]) -> Vec<u8> {
    let mut out = b"SNAP".to_vec();
    out.extend_from_slice(&((pict.len() + 5) as u32).to_be_bytes());
    out.push(0);
    out.extend_from_slice(&embedded(pict));
    out
}
