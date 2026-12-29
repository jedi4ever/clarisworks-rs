use super::*;

const PLAIN: Face = Face {
    bold: false,
    italic: false,
    underline: false,
    strike: false,
};

fn text(text: &str, face: Face) -> Inline {
    Inline::Text {
        text: text.into(),
        face,
        size: 12.0,
    }
}

fn bold() -> Face {
    Face { bold: true, ..PLAIN }
}

fn italic() -> Face {
    Face {
        italic: true,
        ..PLAIN
    }
}

fn render_with(inlines: &[Inline], html_underline: bool) -> String {
    let mut notes = NoteNumbers::default();
    let mut picture = |index: usize| Some(format!("![picture {}](p{index}.png)", index + 1));
    let mut context = InlineContext {
        html_underline,
        note_zones: &[7, 9],
        notes: &mut notes,
        picture: &mut picture,
        links: None,
    };
    render_inlines(inlines, &mut context)
}

fn render(inlines: &[Inline]) -> String {
    render_with(inlines, false)
}

#[test]
fn wraps_styled_runs_and_moves_spaces_outside_the_markers() {
    let inlines = [text("A ", PLAIN), text(" bold ", bold()), text("word.", PLAIN)];
    assert_eq!(render(&inlines), "A  **bold** word.");
}

#[test]
fn never_writes_empty_markers() {
    let inlines = [
        text("x", PLAIN),
        text("   ", bold()),
        text("", italic()),
        text("y", PLAIN),
    ];
    assert_eq!(render(&inlines), "x   y");
}

#[test]
fn merges_runs_that_differ_only_in_size_or_ignored_faces() {
    let big = Inline::Text {
        text: "two".into(),
        face: bold(),
        size: 24.0,
    };
    let underlined = Face {
        underline: true,
        bold: true,
        ..PLAIN
    };
    let inlines = [text("one ", bold()), big, text(" three", underlined)];
    assert_eq!(render(&inlines), "**one two three**");
}

#[test]
fn nests_markers_as_a_stack() {
    let both = Face {
        bold: true,
        italic: true,
        ..PLAIN
    };
    let inlines = [text("a ", bold()), text("b", both), text(" c", bold())];
    assert_eq!(render(&inlines), "**a *b* c**");
}

#[test]
fn shows_strike_through_and_opt_in_underline() {
    let strike = Face {
        strike: true,
        ..PLAIN
    };
    let under = Face {
        underline: true,
        ..PLAIN
    };
    let inlines = [text("gone", strike), text(" and ", PLAIN), text("under", under)];
    assert_eq!(render(&inlines), "~~gone~~ and under");
    assert_eq!(render_with(&inlines, true), "~~gone~~ and <u>under</u>");
}

#[test]
fn escapes_text_but_not_markup() {
    let inlines = [text("2*3 ", PLAIN), text("[x]", bold())];
    assert_eq!(render(&inlines), "2\\*3 **\\[x\\]**");
}

#[test]
fn line_breaks_become_hard_breaks_and_escape_the_next_line_start() {
    let inlines = [
        text("first ", bold()),
        Inline::LineBreak,
        text("  - second", PLAIN),
        Inline::LineBreak,
    ];
    assert_eq!(render(&inlines), "**first**\\\n\\- second");
}

#[test]
fn numbers_cited_notes_and_skips_missing_ones() {
    let inlines = [
        text("a", PLAIN),
        Inline::NoteRef(9),
        text(" b", PLAIN),
        Inline::NoteRef(3),
        Inline::NoteRef(7),
    ];
    assert_eq!(render(&inlines), "a[^1] b[^2]");
}

#[test]
fn places_inline_pictures_where_the_token_is() {
    let inlines = [
        text("see ", PLAIN),
        Inline::Pictures(vec![0]),
        text(" here", PLAIN),
    ];
    assert_eq!(render(&inlines), "see ![picture 1](p0.png) here");
}

#[test]
fn trims_the_paragraph_edges() {
    let inlines = [text("\t  indented  ", PLAIN)];
    assert_eq!(render(&inlines), "indented");
}

#[test]
fn keeps_markers_effective_next_to_punctuation() {
    let note = [text("Note:", bold()), text("Text", PLAIN)];
    assert_eq!(render(&note), "**Note**:Text");
    let dot = [text("scheduled", PLAIN), text(".", bold()), text(" Next", PLAIN)];
    assert_eq!(render(&dot), "scheduled. Next");
    let quoted = [text("word", PLAIN), text("\"x\"", bold()), text(" y", PLAIN)];
    assert_eq!(render(&quoted), "word\"**x\"** y");
    let entity = [text("&", bold()), text("copy;", PLAIN)];
    assert_eq!(render(&entity), "\\&copy;");
}

#[test]
fn escapes_list_numbers_at_line_start_even_when_styled() {
    assert_eq!(render(&[text("1984.", bold())]), "**1984\\.**");
    assert_eq!(render(&[text("#", PLAIN), text("1", bold())]), "\\#**1**");
}
