//! Adds the saved page/column records to a text DSET zone built by `text_frame`.
//! Layout: `docs/format/text-frames.md`, "Stored page columns".

/// One saved column: first character, box width and height, line count, used height, order.
pub struct ColumnSpec {
    pub first_char: u32,
    pub width: i16,
    pub height: i16,
    pub lines: i16,
    pub used_height: i16,
    pub order: i16,
}

/// Bytes per record: 24 (v1), 28 (v2-3), 30 (v4-6).
pub fn record_size(generation: u8) -> usize {
    match generation {
        1 => 24,
        2 | 3 => 28,
        _ => 30,
    }
}

/// Appends `columns` at the end of the DSET zone at the start of `frame` and sets its count.
pub fn with_stored_columns(mut frame: Vec<u8>, generation: u8, columns: &[ColumnSpec]) -> Vec<u8> {
    let size = u32::from_be_bytes(frame[4..8].try_into().unwrap()) as usize;
    let mut records = Vec::new();
    for column in columns {
        let start = records.len();
        records.extend_from_slice(&column.first_char.to_be_bytes());
        records.extend_from_slice(&column.width.to_be_bytes());
        records.extend_from_slice(&column.height.to_be_bytes());
        records.extend_from_slice(&[0, 0, 0, 0]); // pointer
        records.extend_from_slice(&column.lines.to_be_bytes());
        records.extend_from_slice(&column.used_height.to_be_bytes());
        records.extend_from_slice(&[0; 6]);
        records.extend_from_slice(&column.order.to_be_bytes());
        records.resize(start + record_size(generation), 0);
    }
    let end = 8 + size;
    frame.splice(end..end, records.iter().copied());
    frame[4..8].copy_from_slice(&((size + records.len()) as u32).to_be_bytes());
    frame[8..10].copy_from_slice(&(columns.len() as u16).to_be_bytes());
    frame
}
