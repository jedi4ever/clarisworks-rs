use super::*;

/// A presentation zone (no records, 52-byte header) naming `background` and `master`.
fn zone(background: u32, master: u32) -> Vec<u8> {
    let mut out = b"DSET".to_vec();
    out.extend_from_slice(&64u32.to_be_bytes());
    for v in [0u16, 0xffff, 0, 6, 52, 1] {
        out.extend_from_slice(&v.to_be_bytes());
    }
    out.extend_from_slice(&[KIND_PRESENTATION, 0, 0, 1]);
    out.resize(72, 0);
    out[BACKGROUND_AT..BACKGROUND_AT + 4].copy_from_slice(&background.to_be_bytes());
    out[MASTER_AT..MASTER_AT + 4].copy_from_slice(&master.to_be_bytes());
    out
}

fn list(entries: &[(u32, &str, u32)]) -> Vec<u8> {
    let mut out = u32::try_from(entries.len()).unwrap().to_be_bytes().to_vec();
    for &(zone_id, name, value) in entries {
        out.extend_from_slice(&zone_id.to_be_bytes());
        out.extend_from_slice(&ENTRY_MARK.to_be_bytes());
        out.extend_from_slice(&u32::try_from(name.len()).unwrap().to_be_bytes());
        out.extend_from_slice(name.as_bytes());
        out.extend_from_slice(&value.to_be_bytes());
    }
    out
}

fn file(lists: &[Vec<u8>]) -> Vec<u8> {
    let mut out = vec![0u8; 16];
    out.extend_from_slice(&zone(2, 3));
    for l in lists {
        out.extend_from_slice(l);
    }
    out
}

#[test]
fn reads_masters_slides_and_their_notes_pages() {
    let bytes = file(&[
        list(&[(4, "Bullets", 0), (7, "Graphic", 0)]),
        list(&[(9, "Untitled", 0), (12, "Lizards", 5)]),
        list(&[(14, "", 0), (16, "", 0)]),
    ]);
    let show = parse_presentation(&ByteReader::new(&bytes), 100).unwrap();
    assert_eq!((show.background_zone, show.master_zone), (2, 3));
    let masters: Vec<_> = show
        .masters
        .iter()
        .map(|m| (m.zone_id, m.name.as_slice()))
        .collect();
    assert_eq!(masters, [(4, &b"Bullets"[..]), (7, &b"Graphic"[..])]);
    let slides: Vec<_> = show
        .slides
        .iter()
        .map(|s| {
            (
                s.entry.zone_id,
                s.entry.name.as_slice(),
                s.entry.transition,
                s.notes_zone,
            )
        })
        .collect();
    assert_eq!(
        slides,
        [
            (9, &b"Untitled"[..], 0, Some(14)),
            (12, &b"Lizards"[..], 5, Some(16))
        ]
    );
    assert!(show.is_slide(12) && !show.is_slide(4) && !show.is_slide(14));
}

#[test]
fn a_slide_without_a_notes_entry_has_no_notes_page() {
    let bytes = file(&[list(&[]), list(&[(5, "A", 0), (6, "B", 0)]), list(&[(8, "", 0)])]);
    let show = parse_presentation(&ByteReader::new(&bytes), 100).unwrap();
    assert_eq!(show.slides[1].notes_zone, None);
}

#[test]
fn refuses_lists_that_do_not_validate() {
    let good = [list(&[]), list(&[(5, "A", 0)]), list(&[])];
    assert!(parse_presentation(&ByteReader::new(&file(&good)), 100).is_some());
    // A count past the cap or past the end of the file.
    assert!(parse_presentation(&ByteReader::new(&file(&good)), 0).is_none());
    let mut huge = file(&good);
    let at = 16 + 72;
    huge[at..at + 4].copy_from_slice(&0x0fff_ffffu32.to_be_bytes());
    assert!(parse_presentation(&ByteReader::new(&huge), usize::MAX).is_none());
    // An entry without the constant 8, and a truncated list.
    let mut bad = file(&good);
    bad[at + 4 + 4 + 4 + 3] = 9;
    assert!(parse_presentation(&ByteReader::new(&bad), 100).is_none());
    let cut = file(&good);
    assert!(parse_presentation(&ByteReader::new(&cut[..cut.len() - 1]), 100).is_none());
}

#[test]
fn no_presentation_zone_means_no_presentation() {
    let mut bytes = file(&[list(&[]), list(&[]), list(&[])]);
    bytes[16 + 20] = 0;
    assert!(parse_presentation(&ByteReader::new(&bytes), 100).is_none());
}
