use super::*;

/// A list zone: length, count, `ffff`, entry size, header size, a word, header, entries.
fn list(header: &[u8], entry_size: u16, entries: &[Vec<u8>]) -> Vec<u8> {
    let mut body = Vec::new();
    let count = u16::try_from(entries.len()).unwrap();
    body.extend_from_slice(&count.to_be_bytes());
    body.extend_from_slice(&[0xff, 0xff, 0, 0]);
    body.extend_from_slice(&entry_size.to_be_bytes());
    body.extend_from_slice(&u16::try_from(header.len()).unwrap().to_be_bytes());
    body.extend_from_slice(&[0, 1]);
    body.extend_from_slice(header);
    for entry in entries {
        body.extend_from_slice(entry);
    }
    let mut out = u32::try_from(body.len()).unwrap().to_be_bytes().to_vec();
    out.extend(body);
    out
}

fn layout_header(zone: u16, columns: u16, name: &[u8]) -> Vec<u8> {
    let mut header = vec![0, 0];
    header.extend_from_slice(&zone.to_be_bytes());
    header.extend_from_slice(&columns.to_be_bytes());
    header.extend_from_slice(&[0; 6]);
    header.push(u8::try_from(name.len()).unwrap());
    header.extend_from_slice(name);
    header.resize(70, 0);
    header
}

fn part(kind: u8, key: u8, index: u16, height: u16) -> Vec<u8> {
    let mut entry = vec![kind, key];
    entry.extend_from_slice(&index.to_be_bytes());
    entry.extend_from_slice(&height.to_be_bytes());
    entry
}

fn two_layouts() -> Vec<u8> {
    let mut bytes = list(&[], 4, &[vec![0, 0x64, 0x13, 0x2c], vec![0, 0x62, 0xb1, 0xb8]]);
    let form = [part(1, 0x27, 2, 179), part(4, 0, 1, 293)];
    bytes.extend(list(&layout_header(2, 1, b"Form"), 6, &form));
    bytes.extend(list(&[7, 0], 6, &[vec![0, 2, 0, 1, 0x89, 0]]));
    bytes.extend(list(&layout_header(31, 2, b"Labels"), 6, &[part(4, 0, 1, 144)]));
    bytes.extend(list(&[0, 0], 6, &[]));
    let rows = [
        vec![0, 14, 0x40, 0xee],
        vec![0, 6, 0x40, 0x82],
        vec![0, 0, 0x40, 0x82],
    ];
    bytes.extend(list(&[0; 10], 4, &rows));
    bytes
}

#[test]
fn reads_layouts_parts_and_the_record_order() {
    let bytes = two_layouts();
    let lists = read_layouts(&ByteReader::new(&bytes), 0);
    assert_eq!(lists.layouts.len(), 2);
    let form = &lists.layouts[0];
    assert_eq!(
        (form.name.as_slice(), form.graphics_zone, form.columns),
        (&b"Form"[..], 2, 1)
    );
    assert_eq!(form.parts[0].kind, PartKind::Header);
    assert_eq!(
        (form.height_of(PartKind::Header), form.height_of(PartKind::Body)),
        (179.0, 293.0)
    );
    assert_eq!(form.top_of(PartKind::Body), Some(179.0));
    assert_eq!(form.top_of(PartKind::Footer), None);
    assert_eq!(
        (lists.layouts[1].graphics_zone, lists.layouts[1].columns),
        (31, 2)
    );
    assert_eq!(lists.record_rows, vec![14, 6, 0]);
}

#[test]
fn a_layout_that_does_not_validate_drops_them_all() {
    let mut bytes = two_layouts();
    // The first layout's name length (its header + 12, after the 24-byte id list) runs past
    // the name room.
    let name_at = 24 + 16 + 12;
    bytes[name_at] = 40;
    let lists = read_layouts(&ByteReader::new(&bytes), 0);
    assert!(lists.layouts.is_empty() && lists.record_rows.is_empty());
    assert_eq!(read_layouts(&ByteReader::new(&[0, 0, 0]), 0).layouts.len(), 0);
}

#[test]
fn reads_the_current_layout_by_zone_header_size() {
    let mut zone = vec![0u8; 140];
    zone[16..18].copy_from_slice(&88u16.to_be_bytes());
    zone[72..74].copy_from_slice(&7u16.to_be_bytes());
    assert_eq!(read_current_layout(&ByteReader::new(&zone), 0), Some(7));
    zone[16..18].copy_from_slice(&122u16.to_be_bytes());
    zone[96..98].copy_from_slice(&3u16.to_be_bytes());
    assert_eq!(read_current_layout(&ByteReader::new(&zone), 0), Some(3));
    zone[16..18].copy_from_slice(&100u16.to_be_bytes());
    assert_eq!(read_current_layout(&ByteReader::new(&zone), 0), None);
}
