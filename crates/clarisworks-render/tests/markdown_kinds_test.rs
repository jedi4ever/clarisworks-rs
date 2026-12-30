//! Markdown of documents other than word processing (their text in body order) and
//! footnotes that no anchor in the text cites (written after the text, unnumbered).

#[path = "../../clarisworks/tests/support/mod.rs"]
mod support;

use clarisworks::{open_bytes, Encoding};
use clarisworks_render::render_markdown;
use support::table::{pascal, sheet_cell_v5, spreadsheet_document, stored};
use support::{document, text_frame, TextFrameSpec};

#[test]
fn a_spreadsheet_is_a_pipe_table() {
    let cells = vec![
        stored(0, 0, sheet_cell_v5(3, &pascal(b"Name"))),
        stored(1, 0, sheet_cell_v5(3, &pascal(b"Qty"))),
        stored(0, 1, sheet_cell_v5(3, &pascal(b"Pears"))),
    ];
    let doc = open_bytes(&spreadsheet_document(5, &cells)).unwrap();
    let markdown = render_markdown(&doc, Encoding::MacRoman);
    assert!(markdown.contains("| Name | Qty |"), "{markdown}");
    assert!(markdown.contains("| Pears |"), "{markdown}");
}

fn frame(zone_id: u16, text_type: u8, text: &[u8]) -> Vec<u8> {
    let mut chunk = text.to_vec();
    chunk.push(0);
    text_frame(&TextFrameSpec {
        zone_id,
        text_type,
        ..TextFrameSpec::main(6, vec![&chunk])
    })
}

#[test]
fn a_footnote_nothing_cites_follows_the_text() {
    let bytes = document(6, &[frame(1, 0, b"Body text."), frame(7, 0x60, b"Lost note")]);
    let markdown = render_markdown(&open_bytes(&bytes).unwrap(), Encoding::MacRoman);
    assert!(markdown.starts_with("Body text."), "{markdown}");
    assert!(markdown.trim_end().ends_with("Lost note"), "{markdown}");
    assert!(
        !markdown.contains("[^"),
        "no number without an anchor: {markdown}"
    );
}
