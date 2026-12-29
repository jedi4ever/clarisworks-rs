//! Builders for the gradient list of the STYL zone (`docs/format/graphics.md`, Gradients).

use super::styles::record_list;

/// One 40-byte gradient record: colours (8-bit, widened to 16), shape, angle,
/// focus (16.16) and centre box (top, left, bottom, right).
pub fn gradient_record(colors: &[[u8; 3]], shape: u8, angle: i16, focus: i32, centre: [i16; 4]) -> Vec<u8> {
    let mut out = Vec::new();
    for i in 0..4 {
        let rgb = colors.get(i).copied().unwrap_or([0; 3]);
        for channel in rgb {
            out.extend_from_slice(&u16::from_be_bytes([channel, channel]).to_be_bytes());
        }
    }
    out.push(colors.len() as u8);
    out.push(shape);
    out.extend_from_slice(&angle.to_be_bytes());
    out.extend_from_slice(&focus.to_be_bytes());
    for v in centre {
        out.extend_from_slice(&v.to_be_bytes());
    }
    out
}

/// The gradient list: a 64-byte header holding ids 0..31, then the records.
pub fn gradient_list(records: &[&[u8]]) -> Vec<u8> {
    let header: Vec<u8> = (0u16..32).flat_map(u16::to_be_bytes).collect();
    record_list(40, 64, &header, records)
}
