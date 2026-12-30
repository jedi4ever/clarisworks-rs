//! Text runs and their styles (v4–6). A run stores its own font, face, size and colour, and
//! the lookup id of the style it was typed in (`CharRun::style`). Corpus (public, 9,785 runs
//! libmwaw dumps, text frames and database records): 9,766 equal their style's `CHAR` record
//! in all four; the other 19 (records of one stationery database) differ only in the font
//! id: the run holds the Mac font number 20 (Times), outside the document's three-entry font
//! table, while its style names table entry 2, "Times"; AppleWorks prints those words in
//! Times. So the run's values win, and only a font id the font table does not have is taken
//! from the style chain.

use super::{StyleSheet, Styles};
use crate::{CharRun, Generation, TextFrame};

/// Replaces a v4–6 text run's font id that is outside the font table by the font of the
/// nearest character style in its style chain (when that one is inside the table).
pub fn resolve_run_fonts(frames: &mut [TextFrame], styles: &Styles, generation: Generation) {
    if matches!(generation, Generation::ClarisWorks1 | Generation::ClarisWorks2To3) {
        return;
    }
    for run in frames.iter_mut().flat_map(|frame| frame.runs.iter_mut()) {
        resolve_run_font(run, styles.fonts.len(), &styles.sheet);
    }
}

/// One run (see [`resolve_run_fonts`]); `font_count` is the size of the font table.
pub fn resolve_run_font(run: &mut CharRun, font_count: usize, sheet: &StyleSheet) {
    let known = |id: u16| usize::from(id) < font_count;
    if known(run.font_id) {
        return;
    }
    let from_style = run
        .style
        .and_then(|id| sheet.inherited_char_style(id))
        .map(|style| style.font.font_id)
        .filter(|id| known(*id));
    if let Some(font_id) = from_style {
        run.font_id = font_id;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{CharStyle, StyleDef};

    fn sheet() -> StyleSheet {
        let def = |parent_id, char_style_id| StyleDef {
            ruler_id: 0,
            char_style_id,
            cell_format_id: -1,
            name_id: -1,
            graphic_id: -1,
            parent_id,
            ksen_id: -1,
        };
        let times = CharRun {
            font_id: 2,
            ..CharRun::default()
        };
        StyleSheet {
            styles: vec![def(-1, 0), def(0, -1)],
            lookup: vec![0, 1],
            characters: vec![CharStyle {
                font: times,
                ..CharStyle::default()
            }],
            ..StyleSheet::default()
        }
    }

    #[test]
    fn an_unknown_font_id_comes_from_the_style_chain() {
        let mut run = CharRun {
            font_id: 20,
            style: Some(1),
            ..CharRun::default()
        };
        resolve_run_font(&mut run, 3, &sheet());
        assert_eq!(run.font_id, 2);
    }

    #[test]
    fn known_fonts_and_unresolved_styles_stay() {
        let mut known = CharRun {
            font_id: 1,
            style: Some(1),
            ..CharRun::default()
        };
        resolve_run_font(&mut known, 3, &sheet());
        assert_eq!(known.font_id, 1);
        let mut orphan = CharRun {
            font_id: 20,
            style: Some(7),
            ..CharRun::default()
        };
        resolve_run_font(&mut orphan, 3, &sheet());
        assert_eq!(orphan.font_id, 20);
        let mut outside = CharRun {
            font_id: 20,
            style: Some(1),
            ..CharRun::default()
        };
        resolve_run_font(&mut outside, 2, &sheet());
        assert_eq!(outside.font_id, 20, "the style's font must be in the table too");
    }
}
