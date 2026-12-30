//! Character styles and style inheritance on public corpus files (`make corpus`); each check
//! is skipped when its file is absent.

use clarisworks::{parse, SETS_BOLD, SETS_SIZE};

fn corpus_file(relative: &str) -> Option<Vec<u8>> {
    let path =
        std::path::PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("tests run under cargo"))
            .join("../../corpus/files")
            .join(relative);
    let bytes = std::fs::read(&path).ok();
    if bytes.is_none() {
        eprintln!("skipped: {} not found (run make corpus)", path.display());
    }
    bytes
}

#[test]
fn unnamed_run_styles_inherit_the_named_style_they_are_based_on() {
    let Some(bytes) = corpus_file("dexvert/example.cwk") else {
        return;
    };
    let doc = parse(&bytes).unwrap();
    let sheet = &doc.styles;
    // The third run was typed in lookup id 9: 9 -> 8 -> Body (4) -> Default (0).
    let run = doc.text_frames[0].runs[2];
    assert_eq!(run.style, Some(9));
    let chain: Vec<i16> = sheet.chain(9).iter().map(|(id, _)| *id).collect();
    assert_eq!(chain, [9, 8, 4, 0]);
    assert_eq!(sheet.inherited_name(9), Some(&b"Body"[..]));
    assert_eq!(sheet.characters.len(), 9);
    assert!(!sheet.characters[7].in_use);
    let title = sheet.characters[8];
    assert!(title.sets(SETS_BOLD | SETS_SIZE));
    assert_eq!((title.font.size, title.font.face.bold()), (24, true));
}
