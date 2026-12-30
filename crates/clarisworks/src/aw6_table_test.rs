use super::*;

fn be32(v: i32) -> [u8; 4] {
    v.to_be_bytes()
}

/// A table `DSET` (2 cells side by side, one border) followed by its border and cell lists.
fn table_zone() -> Vec<u8> {
    let mut out = b"DSET".to_vec();
    let mut head = vec![0, 0, 0xff, 0xff, 0, 0, 0, 0, 0, 0x3c, 0, 2, TABLE_KIND, 0, 0, 3];
    head.extend(be32(200 * 256));
    head.extend(be32(20 * 256));
    head.resize(0x48, 0);
    out.extend(u32::try_from(head.len()).expect("small").to_be_bytes());
    out.extend(head);
    let list = |records: &[Vec<u8>], size: u16| {
        let mut body = vec![0, u8::try_from(records.len()).expect("few"), 0xff, 0xff, 0, 0];
        body.extend(size.to_be_bytes());
        body.extend([0, 0, 0, 1]);
        for r in records {
            body.extend(r);
        }
        let mut l = u32::try_from(body.len()).expect("small").to_be_bytes().to_vec();
        l.extend(body);
        l
    };
    let mut border = Vec::new();
    for v in [0, 100, 20, 100] {
        border.extend(be32(v * 256));
    }
    border.extend([0, 13]);
    let cell = |left: i32, zone: u32| {
        let mut c = Vec::new();
        for v in [0, left, 20, left + 100, 20, 100] {
            c.extend(be32(v * 256));
        }
        c.extend(zone.to_be_bytes());
        c.extend([0, 0, 0, 12]);
        c
    };
    out.extend(list(&[border], 18));
    out.extend(list(&[cell(0, 5), cell(100, 0)], 32));
    out
}

#[test]
fn reads_size_cells_and_borders() {
    let bytes = table_zone();
    let tables = find_aw6_tables(&ByteReader::new(&bytes));
    assert_eq!(tables.len(), 1);
    let table = &tables[0];
    assert_eq!((table.zone_id, table.size), (3, (200.0, 20.0)));
    assert_eq!(table.cells[0].bounds, [0.0, 0.0, 20.0, 100.0]);
    assert_eq!(
        (table.cells[0].text_zone, table.cells[1].text_zone),
        (Some(5), None)
    );
    assert_eq!(table.cells[1].style, Some(12));
    assert_eq!(table.borders[0].from, (100.0, 0.0));
    assert_eq!(
        (table.borders[0].to, table.borders[0].style),
        ((100.0, 20.0), Some(13))
    );
}

#[test]
fn truncated_zones_never_panic() {
    let bytes = table_zone();
    for len in 0..bytes.len() {
        let found = find_aw6_tables(&ByteReader::new(&bytes[..len]));
        assert!(found.len() <= 1);
    }
}
