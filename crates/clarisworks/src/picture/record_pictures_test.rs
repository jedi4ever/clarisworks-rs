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
