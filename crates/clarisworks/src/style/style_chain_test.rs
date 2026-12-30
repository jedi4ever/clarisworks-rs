use super::*;
use crate::style::style_sheet::StyleName;

fn def(parent_id: i16, name_id: i16, char_style_id: i16) -> StyleDef {
    StyleDef {
        ruler_id: 0,
        char_style_id,
        cell_format_id: -1,
        name_id,
        graphic_id: -1,
        parent_id,
        ksen_id: -1,
    }
}

fn sheet(styles: Vec<StyleDef>) -> StyleSheet {
    let lookup = (0..styles.len())
        .map(|i| i16::try_from(i).expect("small"))
        .collect();
    StyleSheet {
        styles,
        lookup,
        names: vec![
            StyleName {
                lookup_id: 0,
                name: b"Default".to_vec(),
            },
            StyleName {
                lookup_id: 1,
                name: b"Body".to_vec(),
            },
        ],
        characters: vec![
            CharStyle::default(),
            CharStyle {
                uses: 1,
                ..CharStyle::default()
            },
        ],
        ..StyleSheet::default()
    }
}

#[test]
fn follows_parents_to_the_root() {
    // 3 -> 2 -> 1 (Body) -> 0 (Default)
    let s = sheet(vec![def(-1, 0, 0), def(0, 1, 1), def(1, -1, -1), def(2, -1, -1)]);
    let ids: Vec<i16> = s.chain(3).iter().map(|(id, _)| *id).collect();
    assert_eq!(ids, [3, 2, 1, 0]);
    assert_eq!(s.inherited_name(3), Some(&b"Body"[..]));
    assert_eq!(s.inherited_name(0), Some(&b"Default"[..]));
    assert_eq!(s.inherited_char_style(3).map(|c| c.uses), Some(1));
}

#[test]
fn stops_at_cycles_unresolved_parents_and_the_depth_limit() {
    let cycle = sheet(vec![def(1, -1, -1), def(0, -1, -1)]);
    assert_eq!(cycle.chain(0).len(), 2);
    assert_eq!(cycle.inherited_char_style(0), None);
    let dangling = sheet(vec![def(9, -1, -1)]);
    assert_eq!(dangling.chain(0).len(), 1);
    assert_eq!(dangling.chain(5).len(), 0);
    let long: Vec<StyleDef> = (0..40).map(|i| def(i + 1, -1, -1)).collect();
    assert_eq!(sheet(long).chain(0).len(), MAX_STYLE_DEPTH + 1);
}
