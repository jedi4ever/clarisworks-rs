//! QuickTime images for tests: the `QTIM` record AppleWorks 6 stores for
//! QuickTime picture objects (libmwaw `ClarisWksGraph::readQTimeData` /
//! `readNamedPict`), a version 2 PICT whose image is a `$8200`
//! (`CompressedQuickTime`) opcode (Inside Macintosh: QuickTime, ch. 3), and a
//! tiny baseline JPEG built bit by bit (ITU T.81).
// Codecs are passed as `b"jpeg"` literals, hence by reference.
#![allow(
    dead_code,
    clippy::cast_possible_truncation,
    clippy::trivially_copy_pass_by_ref
)]

fn be16(out: &mut Vec<u8>, v: u16) {
    out.extend_from_slice(&v.to_be_bytes());
}

fn be32(out: &mut Vec<u8>, v: u32) {
    out.extend_from_slice(&v.to_be_bytes());
}

/// `QTIM`, two words (1, 1), the codec, a 32-bit length, the image data.
pub fn qtim_record(codec: &[u8; 4], payload: &[u8]) -> Vec<u8> {
    let mut out = b"QTIM".to_vec();
    be16(&mut out, 1);
    be16(&mut out, 1);
    out.extend_from_slice(codec);
    be32(&mut out, payload.len() as u32);
    out.extend_from_slice(payload);
    out
}

/// One-component baseline JPEG of at most 8 x 8 pixels (one block) whose pixels
/// all equal `128 + dc / 8` (`dc` in 256..512). Huffman tables hold one 1-bit code
/// each: DC category 9 and AC end-of-block, so the scan is `0` + 9 bits + `0`.
pub fn tiny_jpeg(width: u16, height: u16, dc: u16) -> Vec<u8> {
    let mut j = vec![0xff, 0xd8];
    j.extend_from_slice(&[0xff, 0xdb, 0, 67, 0]); // DQT, table 0, all ones
    j.extend_from_slice(&[1; 64]);
    j.extend_from_slice(&[0xff, 0xc0, 0, 11, 8]); // SOF0, 8-bit
    be16(&mut j, height);
    be16(&mut j, width);
    j.extend_from_slice(&[1, 1, 0x11, 0]);
    for (class, symbol) in [(0x00, 9), (0x10, 0)] {
        j.extend_from_slice(&[0xff, 0xc4, 0, 20, class, 1]); // DHT, one 1-bit code
        j.extend_from_slice(&[0; 15]);
        j.push(symbol);
    }
    j.extend_from_slice(&[0xff, 0xda, 0, 8, 1, 1, 0, 0, 63, 0]); // SOS
    assert!(
        width <= 8 && height <= 8 && (256..512).contains(&dc),
        "one block, DC category 9"
    );
    let mut bits = vec![false];
    for bit in (0..9).rev() {
        bits.push(dc >> bit & 1 == 1);
    }
    bits.push(false);
    while bits.len() % 8 != 0 {
        bits.push(true);
    }
    for byte in bits.chunks(8) {
        let value = byte.iter().fold(0u8, |acc, &b| acc << 1 | u8::from(b));
        j.push(value);
        if value == 0xff {
            j.push(0);
        }
    }
    j.extend_from_slice(&[0xff, 0xd9]);
    j
}

/// A version 2 PICT: `$001E`, a clip region, `$0032` (`EraseRect`), `$001F`
/// (`OpColor`) and a `$8200` image with `codec`, as the private AppleWorks 6
/// pictures store photos; `mask` adds a 10-byte mask region.
pub fn quicktime_pict(width: u16, height: u16, codec: &[u8; 4], payload: &[u8], mask: bool) -> Vec<u8> {
    let mut p = Vec::new();
    for v in [0, 0, 0, height, width] {
        be16(&mut p, v);
    }
    p.extend_from_slice(&[0x00, 0x11, 0x02, 0xff, 0x0c, 0x00, 0xff, 0xfe, 0, 0]);
    p.extend_from_slice(&[0, 0x48, 0, 0, 0, 0x48, 0, 0]);
    for v in [0, 0, height, width, 0, 0] {
        be16(&mut p, v);
    }
    p.extend_from_slice(&[0x00, 0x1e, 0x00, 0x01, 0x00, 0x0a, 0, 0, 0, 0]);
    for v in [height, width, 0x0032, 0, 0, height, width] {
        be16(&mut p, v);
    }
    p.extend_from_slice(&[0x00, 0x1f, 0x80, 0, 0x80, 0, 0x80, 0, 0x82, 0x00]);
    let mut body = vec![0, 0];
    for v in [0x0001_0000, 0, 0, 0, 0x0001_0000, 0, 0, 0, 0x4000_0000, 0] {
        be32(&mut body, v); // matrix, then the matte size
    }
    body.extend_from_slice(&[0; 8]);
    be16(&mut body, 64);
    for v in [0, 0, height, width] {
        be16(&mut body, v);
    }
    be32(&mut body, 0);
    be32(&mut body, if mask { 10 } else { 0 });
    if mask {
        body.extend_from_slice(&[0, 10, 0, 0, 0, 0]);
        be16(&mut body, height);
        be16(&mut body, width);
    }
    be32(&mut body, 86);
    body.extend_from_slice(codec);
    body.extend_from_slice(&[0; 12]);
    body.extend_from_slice(b"appl");
    body.extend_from_slice(&[0; 8]);
    for v in [width, height, 72, 0, 72, 0] {
        be16(&mut body, v);
    }
    be32(&mut body, payload.len() as u32);
    be16(&mut body, 1);
    body.extend_from_slice(&[0; 32]);
    be16(&mut body, 24);
    be16(&mut body, 0xffff);
    body.extend_from_slice(payload);
    be32(&mut p, body.len() as u32);
    p.extend_from_slice(&body);
    p.extend_from_slice(&[0x00, 0xff]);
    p
}
