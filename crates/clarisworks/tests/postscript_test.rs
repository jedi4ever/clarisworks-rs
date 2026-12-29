mod support;

use clarisworks::parse;
use support::pict::{embedded, pict_v2};

const EPS: &[u8] = b"%!PS-Adobe-2.0 EPSF-1.2\r%%Title: TEST.EPS\r%%BoundingBox: 0 -2 72 36\r%%EndComments\r0 0 moveto\rshowpage\r";

fn document_with(parts: &[Vec<u8>]) -> Vec<u8> {
    let mut bytes = support::header(5, 1, 600);
    for part in parts {
        bytes.extend_from_slice(part);
        bytes.extend_from_slice(b"DSET");
    }
    bytes
}

#[test]
fn finds_length_prefixed_eps_after_its_preview_picture() {
    let doc = parse(&document_with(&[embedded(&pict_v2(20, 10)), embedded(EPS)])).unwrap();
    assert_eq!(doc.pictures.len(), 1);
    assert_eq!(doc.postscript.len(), 1);
    let eps = &doc.postscript[0];
    assert_eq!(eps.data, EPS);
    assert_eq!(eps.bounding_box(), Some([0, -2, 72, 36]));
}

#[test]
fn requires_the_stored_length_to_fit() {
    let mut stored = embedded(EPS);
    stored[0] = 0x7f;
    assert_eq!(parse(&document_with(&[stored])).unwrap().postscript, vec![]);
}

#[test]
fn requires_an_epsf_first_line() {
    let plain = b"%!PS-Adobe-3.0\r%%EndComments\rshowpage\r";
    assert_eq!(
        parse(&document_with(&[embedded(plain)])).unwrap().postscript,
        vec![]
    );
}

#[test]
fn reports_no_bounding_box_when_deferred() {
    let deferred = b"%!PS-Adobe-2.0 EPSF-1.2\r%%BoundingBox: (atend)\r%%EndComments\r";
    let doc = parse(&document_with(&[embedded(deferred)])).unwrap();
    assert_eq!(doc.postscript[0].bounding_box(), None);
}

#[test]
fn never_panics_on_truncated_input() {
    let bytes = document_with(&[embedded(EPS), embedded(EPS)]);
    for len in 0..bytes.len() {
        if let Ok(doc) = parse(&bytes[..len]) {
            for program in &doc.postscript {
                let _ = program.bounding_box();
            }
        }
    }
}
