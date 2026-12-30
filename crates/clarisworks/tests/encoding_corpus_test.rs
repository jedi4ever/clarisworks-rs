//! Encoding detection on the public sample corpus (`make corpus`). The
//! files are not in git, so each check is skipped when its file is absent.

use clarisworks::{parse, Encoding};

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

fn check(relative: &str, expected: Encoding, snippets: &[&str]) {
    let Some(bytes) = corpus_file(relative) else {
        return;
    };
    let doc = parse(&bytes).unwrap();
    assert_eq!(doc.detect_encoding(), expected, "{relative}");
    let text = doc.plain_text(expected);
    for snippet in snippets {
        assert!(text.contains(snippet), "{relative}: no {snippet:?} in {text}");
    }
}

#[test]
fn japanese_summer_greeting_fax_is_shift_jis() {
    check(
        "dexvert/書中見舞",
        Encoding::ShiftJis,
        &[
            "《ファックス番号》",
            "チャーリー・留松",
            "暑中お見舞いもうしあげます",
        ],
    );
}

#[test]
fn japanese_merge_data_is_shift_jis() {
    // A database document: plain text is its records (field names are not printed).
    check(
        "dexvert/差込データ",
        Encoding::ShiftJis,
        &["有限会社", "東京都港区高輪", "千代田区神田司町"],
    );
}

#[test]
fn mac_files_with_curly_quotes_stay_mac_roman() {
    check(
        "dexvert/CSTReferralForm.cwk",
        Encoding::MacRoman,
        &["Student’s Name"],
    );
    // A spreadsheet document: plain text is its cell grid.
    check(
        "dexvert/URGENCE.CWS",
        Encoding::MacRoman,
        &["Adresse de l’hôpital le plus proche"],
    );
}

#[test]
fn files_saved_by_clarisworks_for_windows_hold_mac_roman_text() {
    check("dexvert/example.cwk", Encoding::MacRoman, &["“Example content”"]);
    check(
        "teacurran/lorem_5.0v1_win.cwk",
        Encoding::MacRoman,
        &["Lorem ipsum"],
    );
}
