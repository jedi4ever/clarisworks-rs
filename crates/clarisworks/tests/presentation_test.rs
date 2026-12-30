//! AppleWorks 6 presentations (`docs/format/presentations.md`): the slide model, the plain
//! text libmwaw's `mwaw2text` writes, and one laid-out page per slide.

mod support;

use clarisworks::{parse, Encoding, ObjectKind};
use support::presentation::{presentation, SlideSpec, BACKGROUND, MASTER};

fn two_slides() -> Vec<u8> {
    presentation(&[
        SlideSpec {
            name: "Dragonflies",
            texts: vec![b"Dragonflies", b"Fact one\rFact two"],
            notes: b"first notes",
        },
        SlideSpec {
            name: "Lizards",
            texts: vec![b"Lizards"],
            notes: b"second notes",
        },
    ])
}

#[test]
fn reads_the_slides_their_names_masters_and_notes_pages() {
    let doc = parse(&two_slides()).unwrap();
    let show = doc.presentation.as_ref().expect("a presentation");
    assert_eq!((show.background_zone, show.master_zone), (BACKGROUND, MASTER));
    let masters: Vec<&[u8]> = show.masters.iter().map(|m| m.name.as_slice()).collect();
    assert_eq!(masters, [b"Bullets"]);
    let names: Vec<&[u8]> = show.slides.iter().map(|s| s.entry.name.as_slice()).collect();
    assert_eq!(names, [&b"Dragonflies"[..], b"Lizards"]);
    assert!(show.slides.iter().all(|s| s.notes_zone.is_some()));
    assert!(!show.notes_pages);
}

#[test]
fn plain_text_is_slide_by_slide_with_notes_and_without_the_master_slides() {
    let doc = parse(&two_slides()).unwrap();
    assert_eq!(
        doc.plain_text(Encoding::MacRoman),
        "Dragonflies\nFact one\nFact two\nfirst notes\n\nLizards\nsecond notes"
    );
}

#[test]
fn every_slide_is_a_page_with_the_master_background_underneath() {
    let doc = parse(&two_slides()).unwrap();
    let pages = doc.layout();
    assert_eq!(pages.len(), 2);
    for page in &pages {
        let first_shape = page
            .objects
            .iter()
            .position(|p| p.object.kind == ObjectKind::Rectangle)
            .unwrap();
        let first_text = page
            .objects
            .iter()
            .position(|p| matches!(p.object.kind, ObjectKind::TextFrame { .. }))
            .unwrap();
        assert!(first_shape < first_text, "the master is drawn first");
        // No page setup: US Letter, 36-point margins; the background rect is at 20, 10.
        let rect = &page.objects[first_shape].bounds;
        assert_eq!((rect.left, rect.top), (56.0, 46.0));
    }
    let texts = |page: usize| -> Vec<u16> {
        pages[page]
            .objects
            .iter()
            .filter_map(|p| match p.object.kind {
                ObjectKind::TextFrame { zone_id, .. } => Some(zone_id),
                _ => None,
            })
            .collect()
    };
    assert_eq!(texts(0).len(), 2);
    assert_eq!(texts(1).len(), 1);
}

#[test]
fn notes_pages_follow_their_slide_without_the_master_when_asked() {
    let mut doc = parse(&two_slides()).unwrap();
    doc.presentation.as_mut().unwrap().notes_pages = true;
    let pages = doc.layout();
    assert_eq!(pages.len(), 4);
    let notes = &pages[1];
    assert!(notes
        .objects
        .iter()
        .all(|p| p.object.kind != ObjectKind::Rectangle));
    let zone = doc.presentation.as_ref().unwrap().slides[0].notes_zone.unwrap();
    let shown = doc.slide_text_zones(zone);
    assert!(notes
        .objects
        .iter()
        .any(|p| p.object.linked_zone() == shown.first().copied()));
}

#[test]
fn slide_text_zones_leave_the_master_out() {
    let doc = parse(&two_slides()).unwrap();
    let show = doc.presentation.as_ref().unwrap();
    let master_slide = show.masters[0].zone_id;
    assert_eq!(doc.slide_text_zones(master_slide).len(), 1);
    assert_eq!(doc.slide_text_zones(show.slides[0].entry.zone_id).len(), 2);
    assert_eq!(doc.slide_text_zones(BACKGROUND), Vec::<u16>::new());
}
