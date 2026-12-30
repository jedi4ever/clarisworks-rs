//! Frames store a rotation word like shapes do (generations 4–6: the record's last word,
//! generation 6: six bytes before its end). Public `For Your Information`: a text frame
//! storing 270 prints its title turned upright along the left edge.

mod support;

use clarisworks::{parse, ObjectKind};
use support::graphics::{graphics_zone, record, record_size, RecordSpec};
use support::layout::{text_zone, FRAME};
use support::styles::{document_start, PageSpec};

#[test]
fn a_text_frame_keeps_its_rotation() {
    let mut frame = record(5, &RecordSpec::zone_link([10.0, 20.0, 40.0, 220.0], 7, 0));
    let end = record_size(5);
    frame[end - 2..end].copy_from_slice(&270i16.to_be_bytes());
    let mut bytes = document_start(&PageSpec::letter(5));
    bytes.extend_from_slice(&text_zone(5, 1, 0, b"body"));
    bytes.extend_from_slice(&graphics_zone(5, 2, &[frame]));
    bytes.extend_from_slice(&text_zone(5, 7, FRAME, b"title"));
    let doc = parse(&bytes).unwrap();
    let object = doc
        .layout()
        .into_iter()
        .flat_map(|page| page.objects)
        .find(|p| matches!(p.object.kind, ObjectKind::TextFrame { zone_id: 7, .. }))
        .expect("the frame");
    assert_eq!(object.object.rotation, 270);
}
