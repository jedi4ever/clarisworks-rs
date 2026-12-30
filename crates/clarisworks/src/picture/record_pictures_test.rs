use super::*;

/// A tiny version-1 PICT: size word, frame 0,0,10,20, version opcode, end; `pad` extra bytes.
fn pict_v1(pad: usize) -> Vec<u8> {
    let mut pict = vec![0, 0, 0, 0, 0, 0, 0, 10, 0, 20, 0x11, 0x01, 0xff];
    let len = u16::try_from(pict.len()).expect("short");
    pict[..2].copy_from_slice(&len.to_be_bytes());
    pict.resize(pict.len() + pad, 0);
    pict
}

/// A file with the zone at block 1 (0x200) and one entry per picture, each in its own block.
fn file(picts: &[Vec<u8>]) -> Vec<u8> {
    let base = 0x200;
    let mut out = vec![0u8; base];
    for _ in 0..2 {
        out.extend(LIST_HEADER);
        out.extend([0, 0, 0, 1]);
    }
    out.extend([0, 0, 0, 0x1c]);
    out.extend(u16::try_from(picts.len()).expect("few").to_be_bytes());
    out.extend([0xff, 0xff, 0, 0, 0, 8, 0, 0, 0, 2]);
    for (i, pict) in picts.iter().enumerate() {
        let block = u32::try_from(i + 1).expect("few");
        out.extend(u32::try_from(pict.len() + 8).expect("small").to_be_bytes());
        out.extend([0, 0, 0, 0x14, 0, 1, 0xff, 0xff, 0, 0, 0, 8, 0, 0, 0, 1]);
        out.extend(block.to_be_bytes());
        out.extend(block.to_be_bytes());
    }
    for pict in picts {
        let at = out.len().div_ceil(BLOCK) * BLOCK;
        out.resize(at, 0);
        out.extend(u32::try_from(pict.len()).expect("small").to_be_bytes());
        out.extend(pict);
        out.extend([0, 0, 0, 0]);
    }
    out.resize(out.len().div_ceil(BLOCK) * BLOCK, 0);
    out
}

#[test]
fn reads_each_entry_including_padded_version_1_pictures() {
    let bytes = file(&[pict_v1(0), pict_v1(6)]);
    let pictures = find_record_pictures(&ByteReader::new(&bytes), bytes.len(), Generation::ClarisWorks5);
    assert_eq!(pictures.len(), 2);
    for picture in &pictures {
        let picture = picture.as_ref().expect("picture");
        assert_eq!((picture.version, picture.width(), picture.height()), (1, 20, 10));
        assert_eq!(picture.data.len(), 13);
    }
    assert_eq!(pictures[0].as_ref().map(|p| p.offset), Some(0x404));
}

#[test]
fn older_generations_and_truncated_files_have_none() {
    let bytes = file(&[pict_v1(0)]);
    assert_eq!(
        find_record_pictures(&ByteReader::new(&bytes), bytes.len(), Generation::ClarisWorks4).len(),
        0
    );
    for len in 0..bytes.len() {
        let cut = &bytes[..len];
        let found = find_record_pictures(&ByteReader::new(cut), cut.len(), Generation::AppleWorks6);
        assert!(found.iter().flatten().count() <= 1);
    }
}

fn found(bytes: &[u8]) -> Vec<Option<Picture>> {
    find_record_pictures(&ByteReader::new(bytes), bytes.len(), Generation::ClarisWorks5)
}

/// Offset of entry `i`'s first field (the data size) in a [`file`].
fn entry(i: usize) -> usize {
    0x200 + 48 + i * ENTRY
}

#[test]
fn a_zone_without_entries_is_no_zone() {
    assert_eq!(found(&file(&[])), vec![]);
}

#[test]
fn entries_that_do_not_hold_their_picture_are_none() {
    let mut no_block = file(&[pict_v1(0)]);
    no_block[entry(0) + 20..entry(0) + 24].copy_from_slice(&[0, 0, 0, 0]);
    assert_eq!(found(&no_block), vec![None], "block 0 is the zone itself");
    let mut short = file(&[pict_v1(6)]);
    short[entry(0)..entry(0) + 4].copy_from_slice(&[0, 0, 0, 4]);
    assert_eq!(found(&short), vec![None], "the entry is shorter than the picture");
    let mut tiny = pict_v1(6);
    tiny[1] = 12;
    assert_eq!(
        found(&file(&[tiny])),
        vec![None],
        "a size word below the smallest picture"
    );
    let mut flat = pict_v1(6);
    flat[7] = 0;
    assert_eq!(found(&file(&[flat])), vec![None], "an empty frame");
}

#[test]
fn an_entry_may_hold_a_qtim_record() {
    let mut bytes = file(&[vec![0; 40]]);
    let record = b"QTIM\0\x01\0\x01raw \0\0\0\x04abcd";
    bytes[0x400..0x400 + record.len()].copy_from_slice(record);
    let pictures = found(&bytes);
    let picture = pictures[0].as_ref().expect("the record");
    assert_eq!(
        (picture.format, picture.offset),
        (PictureFormat::QuickTimeRecord, 0x400)
    );
}
