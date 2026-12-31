//! Builders for the document-level structures: `DocHeader`, `PrintInfo`,
//! `DocInfo`, record lists, the STYL zone and the end table.
//! Layouts: `docs/format/page-setup.md` and `docs/format/styles.md`.

use super::kind_offset;

fn be16(out: &mut Vec<u8>, v: u16) {
    out.extend_from_slice(&v.to_be_bytes());
}
fn be32(out: &mut Vec<u8>, v: u32) {
    out.extend_from_slice(&v.to_be_bytes());
}

/// What the page-setup structures of a synthetic file hold.
pub struct PageSpec {
    pub generation: u8,
    /// Height and width in points.
    pub size: (u16, u16),
    /// Top, left, bottom, right in points.
    pub margins: [u16; 4],
    pub header_id: u16,
    pub footer_id: u16,
    /// Pages across and down.
    pub pages: (u16, u16),
    /// Encoded rulers placed before the `PrintInfo` (v1–3 only).
    pub rulers: Vec<Vec<u8>>,
}

impl PageSpec {
    pub fn letter(generation: u8) -> Self {
        PageSpec {
            generation,
            size: (792, 612),
            margins: [72, 54, 36, 18],
            header_id: 0,
            footer_id: 0,
            pages: (1, 1),
            rulers: vec![],
        }
    }
}

const PRINT_INFO_AT: usize = 0x200;

/// Bytes 0 up to the first zone: file header, `DocHeader`, (rulers),
/// `PrintInfo`, the blocks after it and the `DocInfo`.
pub fn document_start(spec: &PageSpec) -> Vec<u8> {
    let g = spec.generation;
    let mut out = vec![g, 7, 0xe1, 0, b'B', b'O', b'B', b'O'];
    if g >= 5 {
        out.extend_from_slice(&[g, 7, 0xe1, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    }
    be16(&mut out, 1);
    be32(&mut out, 0x0123_4567); // a memory pointer, meaningless on disk
    be32(&mut out, 0);
    be16(&mut out, spec.size.0);
    be16(&mut out, spec.size.1);
    for margin in spec.margins.iter().chain(&spec.margins[..2]) {
        be16(&mut out, *margin);
    }
    let rulers_len: usize = spec.rulers.iter().map(Vec::len).sum();
    let rulers_at = if spec.rulers.is_empty() {
        PRINT_INFO_AT
    } else {
        PRINT_INFO_AT - 16 - rulers_len
    };
    out.resize(rulers_at, 0);
    out[kind_offset(g)] = 1;
    // Format > Document, "Start at page" 1 (`style/page_numbering.rs`).
    match g {
        5 => out[96..98].copy_from_slice(&1u16.to_be_bytes()),
        6 => out[100..102].copy_from_slice(&1u16.to_be_bytes()),
        _ => {}
    }
    if let Some(first) = spec.rulers.first() {
        let records: Vec<&[u8]> = spec.rulers.iter().map(Vec::as_slice).collect();
        out.extend_from_slice(&record_list(first.len() as u16, 0, b"", &records));
    }
    out.extend_from_slice(&print_info());
    let blocks = match g {
        1 => 0,
        2 | 3 => 7,
        4 => 4,
        _ => 3,
    };
    for _ in 0..blocks {
        be32(&mut out, 0);
    }
    out.extend_from_slice(&doc_info(spec));
    out
}

/// A Mac `TPrint` record for Letter paper at 72 dpi, with its size prefix.
pub fn print_info() -> Vec<u8> {
    let mut out = vec![0, 0];
    be16(&mut out, 0x78);
    let start = out.len();
    for v in [3u16, 0, 72, 72, 0, 0, 734, 576, 0xffee, 0xffee, 774, 594] {
        be16(&mut out, v);
    }
    out.resize(start + 0x78, 0);
    out
}

fn doc_info(spec: &PageSpec) -> Vec<u8> {
    let size = match spec.generation {
        1 => 352,
        6 => 374,
        _ => 372,
    };
    let mut out = vec![0; size];
    out[16..18].copy_from_slice(&spec.header_id.to_be_bytes());
    out[20..22].copy_from_slice(&spec.footer_id.to_be_bytes());
    out[30..32].copy_from_slice(&spec.pages.0.to_be_bytes());
    out[32..34].copy_from_slice(&spec.pages.1.to_be_bytes());
    out
}

/// A record list: size, count, type -1, 0, record size, header size, 2,
/// header bytes, records.
pub fn record_list(record_size: u16, header_size: u16, header: &[u8], records: &[&[u8]]) -> Vec<u8> {
    let mut body = Vec::new();
    be16(&mut body, records.len() as u16);
    be16(&mut body, 0xffff);
    be16(&mut body, 0);
    be16(&mut body, record_size);
    be16(&mut body, header_size);
    be16(&mut body, 2);
    body.extend_from_slice(header);
    body.resize(12 + usize::from(header_size), 0);
    for record in records {
        let start = body.len();
        body.extend_from_slice(record);
        body.resize(start + usize::from(record_size), 0);
    }
    let mut out = Vec::new();
    be32(&mut out, body.len() as u32);
    out.extend_from_slice(&body);
    out
}

/// A tagged list as stored in the STYL zone (the tag is the list header).
pub fn tagged_list(tag: [u8; 4], record_size: u16, records: &[&[u8]]) -> Vec<u8> {
    record_list(record_size, 4, &tag, records)
}

/// A font-name record of the v4–6 style zone (68 bytes).
pub fn font_name_record(id: u16, script: u16, name: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    be16(&mut out, id);
    be16(&mut out, script);
    out.push(name.len() as u8);
    out.extend_from_slice(name);
    out
}

/// A style definition record (28 bytes, v4–5 layout).
pub fn style_record(ruler_id: i16, name_id: i16) -> Vec<u8> {
    let mut out = vec![
        0xff, 0xff, 0, 0, 0, 1, 0xff, 0xff, 0, 0, 4, 10, 0, 1, 0xff, 0xff, 0, 0,
    ];
    for v in [0i16, 1, 1, ruler_id, name_id] {
        out.extend_from_slice(&v.to_be_bytes());
    }
    out
}

/// The STYL zone (v4 has no total length) followed by an end table that
/// points to it. `zone_at` is the file offset where the zone will sit.
pub fn style_zone_and_end_table(generation: u8, zone_at: usize, lists: &[Vec<u8>]) -> Vec<u8> {
    let mut out = b"STYL".to_vec();
    let body: Vec<u8> = lists.concat();
    if generation >= 5 {
        be32(&mut out, body.len() as u32);
    }
    out.extend_from_slice(&body);
    let table_at = zone_at + out.len();
    out.extend_from_slice(b"ETBL");
    be32(&mut out, 2 * 8 + 16);
    out.extend_from_slice(b"STYL");
    be32(&mut out, zone_at as u32);
    out.extend_from_slice(b"ETBL");
    be32(&mut out, table_at as u32);
    out.extend_from_slice(&[0xff, 0xfe, 0xfd, 0xfc, 0xfb, 0xfa, 0xf9, 0xf8]);
    out.extend_from_slice(&[0xf7, 0xf6, 0xf5, 0xf4, 0xf3, 0xf2, 0xf1, 0xf0]);
    out
}
