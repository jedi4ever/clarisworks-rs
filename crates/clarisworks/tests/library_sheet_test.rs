//! A library's contact sheet (`Document::library_sheet`, `Document::layout`, ADR 0073):
//! entries at their own size in rows on US Letter pages, a page of its own for an entry too
//! large for one, each entry's objects placed in its cell.

mod support;

use clarisworks::{parse, ObjectKind};
use support::graphics::{record, RecordSpec};
use support::library::{library, three_entries, EntrySpec};

#[test]
fn entries_sit_in_one_row_left_to_right_with_their_names_under_them() {
    let doc = parse(&library(&three_entries())).unwrap();
    let sheet = doc.library_sheet().unwrap();
    assert_eq!(sheet.len(), 1);
    assert_eq!((sheet[0].width, sheet[0].height), (612.0, 792.0));
    let cells = &sheet[0].cells;
    assert_eq!(cells.iter().map(|c| c.entry).collect::<Vec<_>>(), [0, 1, 2]);
    // The rectangle (100 x 50) at the margin, the oval (40 x 40) centred in a 72-point cell.
    assert_eq!((cells[0].frame.left, cells[0].frame.top), (36.0, 36.0));
    assert_eq!((cells[0].label.top, cells[0].label.height()), (86.0, 14.0));
    assert_eq!((cells[1].label.left, cells[1].frame.left), (154.0, 170.0));
    assert_eq!(cells[2].frame.left, 244.0);
    let pages = doc.layout();
    assert_eq!(pages.len(), 1);
    let rect = pages[0]
        .objects
        .iter()
        .find(|p| p.object.kind == ObjectKind::Rectangle)
        .unwrap();
    assert_eq!((rect.bounds.left, rect.bounds.top), (36.0, 36.0));
}

#[test]
fn a_full_page_continues_on_the_next_and_a_huge_entry_gets_its_own_page() {
    let mut entries: Vec<EntrySpec> = (0..4)
        .map(|i| EntrySpec::shape(format!("tall {i}").as_bytes(), 3, [0.0, 0.0, 300.0, 400.0]))
        .collect();
    entries.insert(1, EntrySpec::shape(b"wide", 5, [0.0, 0.0, 100.0, 700.0]));
    let doc = parse(&library(&entries)).unwrap();
    let sheet = doc.library_sheet().unwrap();
    let per_page: Vec<Vec<usize>> = sheet
        .iter()
        .map(|p| p.cells.iter().map(|c| c.entry).collect())
        .collect();
    assert_eq!(per_page, [vec![0], vec![1], vec![2, 3], vec![4]]);
    assert_eq!((sheet[1].width, sheet[1].height), (772.0, 792.0));
    assert_eq!(sheet[2].cells[1].frame.top, 36.0 + 314.0 + 18.0);
    assert_eq!(doc.layout().len(), 4);
}

#[test]
fn a_group_reaching_past_its_bounds_gets_room_for_all_of_it() {
    // The group says 50 x 50, its oval reaches 120 to the right.
    let inner = vec![record(5, &RecordSpec::new(5, [0.0, 0.0, 50.0, 120.0]))];
    let entries = vec![
        EntrySpec::group(b"Spill", 2, [0.0, 0.0, 50.0, 50.0], &inner),
        EntrySpec::shape(b"Next", 3, [0.0, 0.0, 10.0, 10.0]),
    ];
    let doc = parse(&library(&entries)).unwrap();
    let cells = &doc.library_sheet().unwrap()[0].cells;
    assert_eq!(cells[0].frame.width(), 120.0);
    assert_eq!(cells[1].label.left, 36.0 + 120.0 + 18.0);
}

#[test]
fn an_empty_library_still_has_a_page() {
    let doc = parse(&library(&[])).unwrap();
    assert_eq!(doc.library.as_ref().unwrap().entries.len(), 0);
    assert_eq!(doc.library_sheet().unwrap().len(), 1);
    assert_eq!(doc.text(), "");
}
