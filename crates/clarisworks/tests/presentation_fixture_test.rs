//! Presentations AppleWorks 6 made itself in the emulator (`tools/emulator/guest/
//! make-slides.applescript` + `make_slides.py`, one thing varied per document): the model,
//! one page per slide, and the plain text against libmwaw's `mwaw2text` 0.3.22 output stored
//! next to each document (its `##### Page N #####` slide separators dropped).

use clarisworks::{parse, Document, Encoding, ObjectKind};
use std::path::PathBuf;

const NAMES: [&str; 9] = [
    "pres-empty",
    "pres-title",
    "pres-two-slides",
    "pres-notes",
    "pres-shape",
    "pres-picture",
    "pres-transition",
    "pres-master-copy",
    "pres-background",
];

fn folder() -> PathBuf {
    PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("tests run under cargo"))
        .join("tests/fixtures/presentations")
}

fn fixture(name: &str) -> Document {
    parse(&std::fs::read(folder().join(format!("{name}.cwk"))).expect("fixture")).unwrap()
}

/// Text without whitespace and without `mwaw2text`'s slide separators.
fn words(text: &str) -> String {
    text.lines()
        .filter(|line| !line.trim().starts_with("##### Page"))
        .flat_map(str::split_whitespace)
        .collect()
}

#[test]
fn plain_text_matches_libmwaw_on_every_synthetic_presentation() {
    for name in NAMES {
        let oracle = std::fs::read_to_string(folder().join(format!("{name}.mwaw2text.txt"))).unwrap();
        let ours = fixture(name).plain_text(Encoding::MacRoman);
        assert_eq!(words(&ours), words(&oracle), "{name}");
    }
}

#[test]
fn every_slide_is_one_page_and_master_slides_are_not_printed() {
    let slides = [1, 1, 2, 1, 1, 1, 1, 2, 1];
    for (name, count) in NAMES.into_iter().zip(slides) {
        let doc = fixture(name);
        let show = doc.presentation.as_ref().expect(name);
        assert_eq!((show.slides.len(), show.masters.len()), (count, 1), "{name}");
        assert_eq!(doc.layout().len(), count, "{name}");
        assert!(show.slides.iter().all(|s| s.notes_zone.is_some()), "{name}");
    }
}

#[test]
fn a_new_slide_copies_the_master_slides_objects() {
    let doc = fixture("pres-master-copy");
    let show = doc.presentation.as_ref().unwrap();
    let text = |zone: u16| -> Vec<String> {
        doc.slide_text_zones(zone)
            .iter()
            .filter_map(|id| doc.text_frames.iter().find(|f| f.zone_id == *id))
            .map(|f| Encoding::MacRoman.decode(&f.text))
            .collect()
    };
    assert_eq!(text(show.masters[0].zone_id), ["Layout words"]);
    // The slide made before the master had text stays empty; the one made after copies it
    // into a text zone of its own.
    assert_eq!(text(show.slides[0].entry.zone_id), Vec::<String>::new());
    assert_eq!(text(show.slides[1].entry.zone_id), ["Layout words"]);
    let copied = doc.slide_text_zones(show.slides[1].entry.zone_id);
    assert_ne!(copied, doc.slide_text_zones(show.masters[0].zone_id));
}

#[test]
fn the_transition_pop_up_index_is_kept() {
    let transitions = |name| fixture(name).presentation.unwrap().slides[0].entry.transition;
    assert_eq!(transitions("pres-transition"), 1, "Box");
    assert_eq!(transitions("pres-empty"), 0, "None");
}

#[test]
fn shapes_and_pictures_sit_on_the_slide_and_the_background() {
    let kinds = |doc: &Document| -> Vec<ObjectKind> {
        doc.layout()[0]
            .objects
            .iter()
            .map(|p| p.object.kind.clone())
            .collect()
    };
    assert!(kinds(&fixture("pres-shape")).contains(&ObjectKind::Rectangle));
    let picture = |doc: &Document| kinds(doc).iter().any(|k| matches!(k, ObjectKind::Picture { .. }));
    assert!(picture(&fixture("pres-picture")));
    let background = fixture("pres-background");
    let zone = background.presentation.as_ref().unwrap().background_zone;
    let in_background = background.layout()[0].objects.iter().any(|p| p.zone_id == zone);
    assert!(
        picture(&background) && in_background,
        "the pasted picture is in the background"
    );
}
