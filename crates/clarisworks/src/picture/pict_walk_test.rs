use super::walk_v2;

/// A version 2 picture: size word, frame, version and header opcodes, `ops`, end.
pub fn picture(ops: &[u8]) -> Vec<u8> {
    let mut pict = vec![0, 0, 0, 0, 0, 0, 0, 100, 0, 200];
    pict.extend_from_slice(&[0x00, 0x11, 0x02, 0xff, 0x0c, 0x00]);
    pict.extend_from_slice(&[0; 24]);
    pict.extend_from_slice(ops);
    pict.extend_from_slice(&[0x00, 0xff]);
    pict
}

#[test]
fn walks_every_opcode_to_the_end() {
    // DefHilite, PnSize, LongComment (kind 2, 3 bytes + pad), FrameRRect.
    let pict = picture(&[
        0x00, 0x1e, 0x00, 0x07, 0, 1, 0, 1, 0x00, 0xa1, 0, 2, 0, 3, 1, 2, 3, 0, 0x00, 0x41, 0, 0, 0, 0, 0,
        10, 0, 10,
    ]);
    let ops = walk_v2(&pict).expect("walks");
    // Data 7 bytes, a pad byte, then the next opcode word.
    let codes: Vec<u16> = ops.iter().map(|op| op.opcode).collect();
    assert_eq!(codes, vec![0x0c00, 0x001e, 0x0007, 0x00a1, 0x0041]);
    assert_eq!((ops[3].len, ops[4].data), (7, ops[3].data + 10));
}

#[test]
fn stops_at_a_pixel_map_or_a_version_1_picture() {
    assert!(walk_v2(&picture(&[0x00, 0x98, 0, 0])).is_none());
    let mut v1 = picture(&[]);
    v1[10..12].copy_from_slice(&[0x11, 0x01]);
    assert!(walk_v2(&v1).is_none());
    // Data running past the end.
    let mut cut = picture(&[0x00, 0x28, 0, 9, 0, 0, 40]);
    cut.truncate(cut.len() - 2);
    assert!(walk_v2(&cut).is_none());
}
