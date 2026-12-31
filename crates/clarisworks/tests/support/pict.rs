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

/// A version 2 picture (frame 200 by 100) drawing `ops` (opcode words with their data)
/// between the header opcode and the end opcode.
pub fn pict_v2_ops(ops: &[u8]) -> Vec<u8> {
    let mut pict = vec![0, 0, 0, 0, 0, 0, 0, 100, 0, 200];
    pict.extend_from_slice(&[0x00, 0x11, 0x02, 0xff, 0x0c, 0x00]);
    pict.extend_from_slice(&[0; 24]);
    pict.extend_from_slice(ops);
    pict.extend_from_slice(&[0x00, 0xff]);
    pict
}

/// One opcode with its data, padded to a word as version 2 opcodes are.
pub fn op(opcode: u16, data: &[u8]) -> Vec<u8> {
    let mut out = opcode.to_be_bytes().to_vec();
    out.extend_from_slice(data);
    if data.len() % 2 == 1 {
        out.push(0);
    }
    out
}

fn counted(prefix: &[u8], text: &[u8]) -> Vec<u8> {
    let mut data = prefix.to_vec();
    data.push(text.len() as u8);
    data.extend_from_slice(text);
    data
}

/// `LongText` (0x28): baseline at (`h`, `v`), then the string.
pub fn long_text(h: i16, v: i16, text: &[u8]) -> Vec<u8> {
    let [v0, v1] = v.to_be_bytes();
    let [h0, h1] = h.to_be_bytes();
    op(0x0028, &counted(&[v0, v1, h0, h1], text))
}

/// `DHText` (0x29): `dh` right of the previous text, then the string.
pub fn dh_text(dh: u8, text: &[u8]) -> Vec<u8> {
    op(0x0029, &counted(&[dh], text))
}

/// `DVText` (0x2a): `dv` below the previous text, then the string.
pub fn dv_text(dv: u8, text: &[u8]) -> Vec<u8> {
    op(0x002a, &counted(&[dv], text))
}

/// `DHDVText` (0x2b): `dh` right and `dv` below the previous text, then the string.
pub fn dhdv_text(dh: u8, dv: u8, text: &[u8]) -> Vec<u8> {
    op(0x002b, &counted(&[dh, dv], text))
}

/// `FontName` (0x2c): length word, font number, Pascal name.
pub fn font_name(id: i16, name: &[u8]) -> Vec<u8> {
    let mut data = ((3 + name.len()) as u16).to_be_bytes().to_vec();
    data.extend_from_slice(&id.to_be_bytes());
    data.extend_from_slice(&counted(&[], name));
    op(0x002c, &data)
}

/// `Origin` (0x0c): shifts the coordinates of what follows by (`dh`, `dv`).
pub fn origin(dh: i16, dv: i16) -> Vec<u8> {
    let mut data = dh.to_be_bytes().to_vec();
    data.extend_from_slice(&dv.to_be_bytes());
    op(0x000c, &data)
}
