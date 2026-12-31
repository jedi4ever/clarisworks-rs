//! AppleWorks 6 tables in synthetic documents made by AppleWorks 6 in the emulator
//! (`tools/emulator/guest/make-tables.applescript`): cells, borders and the cell text zone.

use clarisworks::{parse, Encoding, FramePosition};

fn fixture(name: &str) -> clarisworks::Document {
    let path =
        std::path::PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("tests run under cargo"))
            .join("tests/fixtures/aw6-tables")
            .join(name);
    parse(&std::fs::read(&path).expect("fixture")).unwrap()
}

#[test]
fn a_two_by_three_table_has_six_cells_and_seventeen_border_segments() {
    let doc = fixture("table-2x3-text.cwk");
    assert_eq!(doc.aw6_tables.len(), 1);
    let table = &doc.aw6_tables[0];
    assert_eq!(table.size, (466.0, 51.0));
    assert_eq!((table.cells.len(), table.borders.len()), (6, 17));
    let a1 = table.cells[0];
    assert_eq!((a1.bounds[0], a1.bounds[1], a1.bounds[2]), (0.0, 0.0, 29.0));
    let zone = a1.text_zone.expect("A1 has text");
    let frame = doc
        .text_frames
        .iter()
        .find(|f| f.zone_id == zone)
        .expect("cell text");
    assert_eq!(frame.position, FramePosition::Table);
    assert!(Encoding::MacRoman.decode(&frame.text).starts_with("a1\tb1"));
    assert!(table.cells[1..].iter().all(|c| c.text_zone.is_none()));
}

/// Plain text reads a table's cells in its cell list's order (row by row, as AppleWorks lays
/// them out and libmwaw sends them), not in the order of their text zones or of the text boxes
/// in the cells' graphics zone (public `writer__ClarisWorks_6.0.cwk`: a cell typed
/// last has the highest zone id and the last text box).
#[test]
fn plain_text_reads_cells_in_the_cell_list_order() {
    let mut doc = fixture("table-2x3-text.cwk");
    let first = doc.aw6_tables[0].cells[0].text_zone.expect("A1 has text");
    let mut later = doc
        .text_frames
        .iter()
        .find(|f| f.zone_id == first)
        .expect("cell text")
        .clone();
    later.zone_id = 900;
    later.text = b"typed later\r".to_vec();
    later.runs.truncate(1);
    later.paragraphs.truncate(1);
    later.stored_columns.clear();
    later.tokens.clear();
    doc.text_frames.push(later);
    let group = doc
        .graphics
        .iter_mut()
        .find(|g| g.objects.iter().any(|o| o.linked_zone() == Some(first)))
        .expect("the cells' graphics zone");
    let mut object = group.objects[0].clone();
    if let clarisworks::ObjectKind::TextFrame { zone_id, .. } = &mut object.kind {
        *zone_id = 900;
    }
    group.objects.push(object);
    doc.aw6_tables[0].cells[0].text_zone = Some(900);
    doc.aw6_tables[0].cells[1].text_zone = Some(first);
    let text = doc.plain_text(Encoding::MacRoman);
    let (later_at, first_at) = (text.find("typed later"), text.find("a1"));
    assert!(later_at.is_some() && later_at < first_at, "{text:?}");
}

#[test]
fn rows_and_columns_follow_the_dialog() {
    let three_by_two = fixture("table-3x2-text.cwk");
    assert_eq!(three_by_two.aw6_tables[0].cells.len(), 6);
    let widths: Vec<f32> = three_by_two.aw6_tables[0].cells[..2]
        .iter()
        .map(|c| c.bounds[3] - c.bounds[1])
        .collect();
    assert_eq!(widths, [233.0, 233.0]);
    let one = fixture("table-1x1-long.cwk");
    assert_eq!(
        (one.aw6_tables[0].cells.len(), one.aw6_tables[0].borders.len()),
        (1, 4)
    );
}

#[test]
fn cell_text_is_placed_by_its_table_not_as_page_objects() {
    // The graphics zone holding the cells' text boxes has no father in the zone graph; it is
    // drawn inside the table (clarisworks-render), never again at the page's top-left corner.
    let doc = fixture("table-2x3-text.cwk");
    let cells: Vec<u16> = doc.aw6_tables[0]
        .cells
        .iter()
        .filter_map(|c| c.text_zone)
        .collect();
    let placed_cells = doc
        .layout()
        .iter()
        .flat_map(|page| &page.objects)
        .filter(|placed| matches!(placed.object.kind, clarisworks::ObjectKind::TextFrame { zone_id, .. } if cells.contains(&zone_id)))
        .count();
    assert_eq!(placed_cells, 0);
}
