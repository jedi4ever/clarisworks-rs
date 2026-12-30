//! Tests of `field.rs`.

use super::{parse_field_directory, ByteReader, FieldKind};

/// A field directory of `count` records of `size` bytes, each named `name`.
fn directory(count: u16, size: u16, name: &[u8], kind: u8) -> Vec<u8> {
    let mut body = Vec::new();
    for v in [count, 0xffff, 0, size, 0, 0] {
        body.extend_from_slice(&v.to_be_bytes());
    }
    let stored = name.len().min(63);
    for _ in 0..count {
        let mut record = vec![0u8; usize::from(size)];
        record[0] = u8::try_from(name.len()).unwrap();
        record[1..=stored].copy_from_slice(&name[..stored]);
        record[64] = kind;
        body.extend_from_slice(&record);
    }
    let mut out = u32::try_from(body.len()).unwrap().to_be_bytes().to_vec();
    out.extend_from_slice(&body);
    out
}

fn kinds(bytes: &[u8], generation: u8) -> Option<Vec<FieldKind>> {
    let (fields, _) = parse_field_directory(&ByteReader::new(bytes), 0, generation)?;
    Some(fields.iter().map(|f| f.kind).collect())
}

#[test]
fn kind_bytes_seven_and_eight_are_formulas_only_in_claris_works_4() {
    assert_eq!(
        kinds(&directory(1, 172, b"Total", 8), 4),
        Some(vec![FieldKind::Summary])
    );
    assert_eq!(
        kinds(&directory(1, 172, b"Total", 7), 4),
        Some(vec![FieldKind::Calculation])
    );
    assert_eq!(
        kinds(&directory(1, 172, b"Clip", 7), 5),
        Some(vec![FieldKind::Multimedia])
    );
    assert_eq!(
        kinds(&directory(1, 172, b"Odd", 8), 5),
        Some(vec![FieldKind::Unknown(8)])
    );
    assert_eq!(
        kinds(&directory(1, 118, b"Sum", 5), 1),
        Some(vec![FieldKind::Summary])
    );
    assert_eq!(
        kinds(&directory(1, 172, b"Pick", 6), 5),
        Some(vec![FieldKind::RadioButtons])
    );
    assert_eq!(
        kinds(&directory(1, 172, b"Calc", 10), 6),
        Some(vec![FieldKind::Calculation])
    );
    assert_eq!(
        kinds(&directory(1, 172, b"Sum", 11), 6),
        Some(vec![FieldKind::Summary])
    );
}

#[test]
fn a_text_field_with_the_value_list_flag_is_a_value_list_after_version_one() {
    let mut bytes = directory(1, 172, b"Size", 0);
    // The subtype word at +117 of the record (records start after 4 + 12 bytes).
    bytes[16 + 118] = 0x80;
    assert_eq!(kinds(&bytes, 5), Some(vec![FieldKind::ValueList]));
    assert_eq!(kinds(&bytes, 1), Some(vec![FieldKind::Text]));
}

#[test]
fn refuses_empty_directories_odd_record_sizes_and_long_names() {
    assert_eq!(kinds(&directory(0, 172, b"", 0), 5), None);
    assert_eq!(kinds(&directory(1, 100, b"Name", 0), 5), None);
    assert_eq!(kinds(&directory(1, 172, &[b'n'; 64], 0), 5), None);
    assert_eq!(
        kinds(&directory(2, 172, &[b'n'; 63], 0), 5).map(|k| k.len()),
        Some(2)
    );
}
