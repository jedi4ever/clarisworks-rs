use super::{crc32, zip_stored};

fn u16_at(bytes: &[u8], at: usize) -> usize {
    usize::from(u16::from_le_bytes([bytes[at], bytes[at + 1]]))
}

fn u32_at(bytes: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap())
}

#[test]
fn crc32_matches_the_standard_check_value() {
    assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
    assert_eq!(crc32(b""), 0);
}

/// Reads the archive back through its central directory: (name, bytes) per entry.
fn entries(zip: &[u8]) -> Vec<(String, Vec<u8>)> {
    let end = zip.len() - 22;
    assert_eq!(u32_at(zip, end), 0x0605_4b50);
    let count = u16_at(zip, end + 10);
    let mut at = u32_at(zip, end + 16) as usize;
    let mut out = Vec::new();
    for _ in 0..count {
        assert_eq!(u32_at(zip, at), 0x0201_4b50);
        let crc = u32_at(zip, at + 16);
        let size = u32_at(zip, at + 20) as usize;
        let name_len = u16_at(zip, at + 28);
        let local = u32_at(zip, at + 42) as usize;
        let name = String::from_utf8(zip[at + 46..at + 46 + name_len].to_vec()).unwrap();
        assert_eq!(u32_at(zip, local), 0x0403_4b50);
        assert_eq!(u16_at(zip, local + 8), 0, "stored");
        let data_at = local + 30 + u16_at(zip, local + 26);
        let data = zip[data_at..data_at + size].to_vec();
        assert_eq!(crc32(&data), crc);
        out.push((name, data));
        at += 46 + name_len;
    }
    out
}

#[test]
fn stores_files_that_read_back_through_the_central_directory() {
    let files = vec![
        ("Lettre à Jean.md".to_string(), &b"# Hello\n"[..]),
        (
            "pictures/a-picture-1.png".to_string(),
            &[0x89, b'P', b'N', b'G'][..],
        ),
    ];
    let zip = zip_stored(&files).unwrap();
    let back = entries(&zip);
    assert_eq!(back.len(), 2);
    assert_eq!(back[0], ("Lettre à Jean.md".to_string(), b"# Hello\n".to_vec()));
    assert_eq!(back[1].0, "pictures/a-picture-1.png");
    assert_eq!(u16_at(&zip, 6) & (1 << 11), 1 << 11, "UTF-8 names");
    assert_eq!(entries(&zip_stored(&[]).unwrap()).len(), 0);
}

#[test]
fn refuses_names_that_leave_the_archive_folder() {
    for name in ["../evil", "/abs", "a/../../b", "a\\b", "", "a//b"] {
        assert_eq!(zip_stored(&[(name.to_string(), &b"x"[..])]), None, "{name}");
    }
}
