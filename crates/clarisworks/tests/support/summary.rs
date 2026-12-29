//! Document summary (`DSUM`) fixtures: six length-prefixed Pascal strings.

/// The header offset of the summary for a generation byte (4, 5 or 6).
pub fn summary_offset(generation: u8) -> usize {
    match generation {
        4 => 0x14c,
        5 => 0x158,
        _ => 0x56c,
    }
}

/// Title, category, description, author, version, keywords; empty = a zero length word.
pub fn summary_strings(fields: [&[u8]; 6]) -> Vec<u8> {
    let mut out = Vec::new();
    for field in fields {
        if field.is_empty() {
            out.extend_from_slice(&0u32.to_be_bytes());
            continue;
        }
        out.extend_from_slice(&(field.len() as u32 + 1).to_be_bytes());
        out.push(field.len() as u8);
        out.extend_from_slice(field);
    }
    out
}

/// A file of `generation` with the summary strings in its header.
pub fn file_with_summary(generation: u8, fields: [&[u8]; 6]) -> Vec<u8> {
    let at = summary_offset(generation);
    let strings = summary_strings(fields);
    let mut file = super::header(generation, 0, at + strings.len() + 64);
    file[at..at + strings.len()].copy_from_slice(&strings);
    file
}
