//! The 54 public ClarisWorks 5 libraries (`make corpus` keeps them in `corpus/libraries/`):
//! every one opens under the default limits, its entries pair with its names, every entry
//! lands on the contact sheet, and each holds the number of entries its palette lists.
//! Skipped when the corpus is absent.

use clarisworks::{parse_with, probe_kind, FileKind, Limits};
use std::path::PathBuf;

/// Entries per library (file name without the `ClarisWorks Libraries__` prefix).
const ENTRIES: [(&str, usize); 54] = [
    ("AV and Technology Equipment", 10),
    ("Animals", 16),
    ("Architecture and Design__Appliances", 34),
    ("Architecture and Design__Architecture", 83),
    ("Architecture and Design__Furniture", 48),
    ("Architecture and Design__Office Furniture", 70),
    ("Arrows", 50),
    ("Awards", 7),
    ("Balloons", 8),
    ("Business Images", 37),
    ("Chemistry", 37),
    ("Common Symbols", 8),
    ("Community", 45),
    ("Computers", 30),
    ("Education", 33),
    ("Events and Holidays", 32),
    ("Flags", 67),
    ("Food Groups", 5),
    ("Foods 1", 35),
    ("Foods 2", 12),
    ("Foods 3", 15),
    ("Hands", 25),
    ("Letters", 36),
    ("Maps and Geography__Globes", 4),
    ("Maps and Geography__Map Symbols", 56),
    ("Maps and Geography__USA Maps", 51),
    ("Maps and Geography__World Maps 1", 6),
    ("Maps and Geography__World Maps 2", 3),
    ("Maps and Geography__World Maps 3", 3),
    ("Maps and Geography__World Maps 4", 4),
    ("Road Signs - USA", 24),
    ("Sea Creatures", 7),
    ("Shapebursts", 6),
    ("Slides__Basic", 10),
    ("Slides__Book Report", 6),
    ("Slides__Business Plan", 7),
    ("Slides__Classic", 13),
    ("Slides__Elegant", 13),
    ("Slides__Field Trip", 7),
    ("Slides__Financial Report", 7),
    ("Slides__Hip", 13),
    ("Slides__My Summer Vacation", 9),
    ("Slides__Science Report", 9),
    ("Slides__Techno", 13),
    ("Sports 1", 7),
    ("Sports 2", 7),
    ("Stars", 6),
    ("Tools", 12),
    ("Transportation", 15),
    ("Weather", 64),
    ("World Wide Web__Classic Library", 12),
    ("World Wide Web__Elegant Library", 12),
    ("World Wide Web__Hip Library", 12),
    ("World Wide Web__Professional Library", 12),
];

fn libraries() -> Vec<(String, Vec<u8>)> {
    let dir = PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("tests run under cargo"))
        .join("../../corpus/libraries/infinite-mac");
    let Ok(entries) = std::fs::read_dir(&dir) else {
        eprintln!("skipped: {} not found (run make corpus)", dir.display());
        return Vec::new();
    };
    let mut files: Vec<(String, Vec<u8>)> = entries
        .filter_map(Result::ok)
        .map(|e| {
            (
                e.file_name().to_string_lossy().into_owned(),
                std::fs::read(e.path()).unwrap(),
            )
        })
        .collect();
    files.sort();
    files
}

#[test]
fn every_public_library_decodes_with_its_named_entries() {
    let files = libraries();
    if files.is_empty() {
        return;
    }
    assert_eq!(files.len(), ENTRIES.len());
    let mut total = 0;
    for (name, bytes) in &files {
        assert_eq!(probe_kind(bytes), Some(FileKind::Library), "{name}");
        let doc = parse_with(bytes, &Limits::default()).unwrap_or_else(|e| panic!("{name}: {e}"));
        let library = doc
            .library
            .as_ref()
            .unwrap_or_else(|| panic!("{name}: no library"));
        let short = name.trim_start_matches("ClarisWorks Libraries__");
        let expected = ENTRIES.iter().find(|(n, _)| *n == short).map(|(_, c)| *c);
        assert_eq!(Some(library.entries.len()), expected, "{name}");
        assert!(
            library.entries.iter().all(|e| !e.name.is_empty()),
            "{name}: unnamed entry"
        );
        assert!(!doc.fonts.is_empty(), "{name}: no fonts");
        let sheet = doc.library_sheet().unwrap();
        let placed: usize = sheet.iter().map(|p| p.cells.len()).sum();
        assert_eq!(
            placed,
            library.entries.len(),
            "{name}: entries missing from the sheet"
        );
        assert_eq!(doc.layout().len(), sheet.len(), "{name}");
        assert!(!doc.text().is_empty(), "{name}");
        total += library.entries.len();
    }
    assert_eq!(total, 1173);
}

#[test]
fn the_field_trip_slides_hold_their_own_titles() {
    let Some((_, bytes)) = libraries()
        .into_iter()
        .find(|(n, _)| n.ends_with("Slides__Field Trip"))
    else {
        return;
    };
    let doc = parse_with(&bytes, &Limits::default()).unwrap();
    let text = doc.text();
    assert!(
        text.starts_with("Title\nField Trip\nYour Name\nYour Class\n\nOutline\n"),
        "{text}"
    );
    assert!(text.contains("\n\nTrip Details\nTrip Details\n"), "{text}");
}
