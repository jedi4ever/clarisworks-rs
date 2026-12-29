use super::*;

#[test]
fn escapes_inline_markup_characters() {
    assert_eq!(escape_text("a*b_c`d"), "a\\*b\\_c\\`d");
    assert_eq!(
        escape_text("[link](x) <b> ~~s~~ a|b \\"),
        "\\[link\\](x) \\<b> \\~\\~s\\~\\~ a\\|b \\\\"
    );
}

#[test]
fn escapes_ampersands_only_where_an_entity_could_start() {
    assert_eq!(escape_text("Tom & Jerry"), "Tom & Jerry");
    assert_eq!(escape_text("R&D"), "R\\&D");
    assert_eq!(escape_text("&copy; &#169;"), "\\&copy; \\&#169;");
}

#[test]
fn leaves_ordinary_text_and_unicode_alone() {
    assert_eq!(
        escape_text("Hello, world. «Name» 日本語 #1 - ok"),
        "Hello, world. «Name» 日本語 #1 - ok"
    );
}

#[test]
fn escapes_block_markers_at_line_start() {
    assert_eq!(escape_line_start("# not a heading"), "\\# not a heading");
    assert_eq!(escape_line_start("- not a list"), "\\- not a list");
    assert_eq!(escape_line_start("+ plus"), "\\+ plus");
    assert_eq!(escape_line_start("> quote"), "\\> quote");
    assert_eq!(escape_line_start("==="), "\\===");
    assert_eq!(escape_line_start("1984. A year"), "1984\\. A year");
    assert_eq!(escape_line_start("2) second"), "2\\) second");
    assert_eq!(
        escape_line_start("1234567890. too long for a list"),
        "1234567890. too long for a list"
    );
    assert_eq!(escape_line_start("12 apples"), "12 apples");
    assert_eq!(escape_line_start("plain"), "plain");
}

#[test]
fn escapes_table_cells() {
    assert_eq!(escape_cell("a|b\nc"), "a\\|b<br>c");
    assert_eq!(escape_cell("  padded  "), "padded");
}

#[test]
fn escapes_heading_hashes() {
    assert_eq!(escape_heading("Part #2 #"), "Part \\#2 \\#");
}
