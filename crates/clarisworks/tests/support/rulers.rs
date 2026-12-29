//! Builder for ruler records (layout: `docs/format/styles.md`, Rulers).

fn be16(out: &mut Vec<u8>, v: u16) {
    out.extend_from_slice(&v.to_be_bytes());
}

/// A ruler record. `generation` picks the size (92, 96 or 108 bytes).
pub struct RulerSpec {
    pub align_and_spacing: u16,
    /// First-line, left, right indents in points.
    pub indents: [i16; 3],
    pub space_before: u8,
    pub space_after: u8,
    /// Position and flag byte of each tab stop.
    pub tabs: Vec<(i16, u8)>,
}

pub fn ruler_record(generation: u8, spec: &RulerSpec) -> Vec<u8> {
    let mut out = Vec::new();
    if generation >= 4 {
        out.extend_from_slice(&[0xff, 0xff, 0, 0, 0, 1, 0, 0, 1, 0xff, 0, 0]);
    }
    be16(&mut out, 1); // use count
    be16(&mut out, spec.align_and_spacing);
    for indent in spec.indents {
        out.extend_from_slice(&indent.to_be_bytes());
    }
    if generation >= 2 {
        out.extend_from_slice(&[spec.space_before, 0, spec.space_after, 0]);
    }
    out.push(0);
    out.push(spec.tabs.len() as u8);
    for (position, flags) in &spec.tabs {
        out.extend_from_slice(&position.to_be_bytes());
        out.extend_from_slice(&[*flags, b'.']);
    }
    let size = match generation {
        1 => 92,
        2 | 3 => 96,
        _ => 108,
    };
    out.resize(size, 0);
    out
}
