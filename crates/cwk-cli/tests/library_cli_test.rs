//! Runs the real `cwk` on the committed synthetic clip-art library (ADR 0073): `info` lists
//! the entries, `text` their names and text, `images` one SVG per entry, `pdf` and `svg` the
//! contact sheet, `md` the gallery with its entry files.

use std::path::PathBuf;
use std::process::Command;

fn library() -> PathBuf {
    PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("tests run under cargo"))
        .join("../clarisworks/tests/fixtures/libraries/builder-shapes")
}

fn scratch_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("cwk-library-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn cwk(args: &[&str]) -> String {
    let result = Command::new(env!("CARGO_BIN_EXE_cwk"))
        .args(args)
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    String::from_utf8_lossy(&result.stdout).into_owned()
}

#[test]
fn info_lists_the_entries_and_text_their_names() {
    let path = library();
    let info = cwk(&["info", path.to_str().unwrap()]);
    assert!(
        info.contains("library: 4 entries (creator BOBO, created by 05077500)"),
        "{info}"
    );
    assert!(info.contains("  2: \"Filled oval\" shape, 90 x 60 pt"), "{info}");
    assert!(info.contains("  4: \"Two shapes\" drawing, 50 x 50 pt"), "{info}");
    let text = cwk(&["text", path.to_str().unwrap()]);
    assert_eq!(
        text,
        "Rectangle\n\nFilled oval\n\nText box\nHello from a library\n\nTwo shapes\n"
    );
}

#[test]
fn images_writes_one_svg_per_entry_and_pdf_the_contact_sheet() {
    let dir = scratch_dir("images");
    let path = library();
    let report = cwk(&["images", "--out", dir.to_str().unwrap(), path.to_str().unwrap()]);
    for n in 1..=4 {
        let svg = std::fs::read_to_string(dir.join(format!("builder-shapes-entry-{n}.svg"))).unwrap();
        assert!(svg.starts_with("<svg"), "{svg}");
    }
    assert!(report.contains("(\"Text box\", text, 160 x 30 pt)"), "{report}");
    let pdf = dir.join("sheet.pdf");
    let wrote = cwk(&["pdf", "--out", pdf.to_str().unwrap(), path.to_str().unwrap()]);
    assert!(wrote.contains("(1 page,"), "{wrote}");
    cwk(&["svg", "--out", dir.to_str().unwrap(), path.to_str().unwrap()]);
    let page = std::fs::read_to_string(dir.join("builder-shapes-page-1.svg")).unwrap();
    assert!(page.contains(">Filled oval<") && page.contains(">Hello from a library<"));
    let md = cwk(&[
        "md",
        "--out",
        dir.join("md/").to_str().unwrap(),
        path.to_str().unwrap(),
    ]);
    assert!(md.starts_with("wrote"), "{md}");
    let gallery = std::fs::read_to_string(dir.join("md/builder-shapes.md")).unwrap();
    assert!(
        gallery.contains("## Filled oval\n\n![Filled oval](builder-shapes-entry-2.svg)"),
        "{gallery}"
    );
    assert!(dir.join("md/builder-shapes-entry-4.svg").exists());
    std::fs::remove_dir_all(&dir).unwrap();
}
