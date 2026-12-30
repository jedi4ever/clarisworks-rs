//! Named styles of v4–6 (STYL zone lists `STYL`, `LKUP`, `NAME`, `GRPH`, `CHAR`, `KSEN`).
//!
//! Text refers to styles through a lookup id: `LKUP` record *i* holds the
//! index of the style definition. A definition (28 bytes, 30 in v6 with an
//! extra word before the name id) names, among others, the style it is based
//! on, its ruler, character style and name. `NAME` records: lookup id i16,
//! then (records over 4 bytes) a Pascal name. Source: libmwaw
//! `ClarisWksStyleManager::readStylesDef`, `readLookUp`, `readStyleNames`;
//! layout in `docs/format/styles.md`. Parent chains: `style_chain.rs`.

use super::char_style::{parse_char_styles, CharStyle};
use super::graph_style::{parse_graph_style, GraphStyle};
use super::ksen::{parse_ksen, Ksen};
use super::record_list::RecordList;
use super::style_zone::StyleZone;
use crate::byte_reader::ByteReader;
use crate::Generation;
use serde::Serialize;

/// One style definition (fields libmwaw has not named are not kept).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct StyleDef {
    /// Index into the ruler list, or -1.
    pub ruler_id: i16,
    /// Index into the style zone's `CHAR` list, or -1.
    pub char_style_id: i16,
    /// Index into the style zone's `CELL` list (spreadsheet cell formats), or -1.
    pub cell_format_id: i16,
    /// Index into [`StyleSheet::names`], or -1 for an unnamed style.
    pub name_id: i16,
    /// Index into [`StyleSheet::graphics`], or -1.
    pub graphic_id: i16,
    /// Lookup id of the style this one is based on (+16), or -1 for a root style.
    pub parent_id: i16,
    /// Index into [`StyleSheet::ksen`] (+26, AppleWorks 6 only), or -1.
    pub ksen_id: i16,
}

/// A style name as listed in `NAME`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct StyleName {
    /// The lookup id the name belongs to.
    pub lookup_id: i16,
    /// Raw name bytes (document encoding).
    pub name: Vec<u8>,
}

/// The document's style definitions, lookup table and names.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct StyleSheet {
    /// The style definitions.
    pub styles: Vec<StyleDef>,
    /// Lookup id → index into `styles` (-1 for none).
    pub lookup: Vec<i16>,
    /// The style names.
    pub names: Vec<StyleName>,
    /// The `GRPH` list: line and fill of styled cells.
    pub graphics: Vec<GraphStyle>,
    /// The `CHAR` list: character styles (font, face, size, colour).
    pub characters: Vec<CharStyle>,
    /// The `KSEN` list (AppleWorks 6): table cell line kinds.
    pub ksen: Vec<Ksen>,
}

impl StyleSheet {
    /// The style definition a lookup id points to.
    #[must_use]
    pub fn style(&self, lookup_id: i16) -> Option<&StyleDef> {
        let index = *self.lookup.get(usize::try_from(lookup_id).ok()?)?;
        self.styles.get(usize::try_from(index).ok()?)
    }

    /// The name of the style a lookup id points to, if that style is named.
    #[must_use]
    pub fn style_name(&self, lookup_id: i16) -> Option<&[u8]> {
        let name_id = usize::try_from(self.style(lookup_id)?.name_id).ok()?;
        self.names.get(name_id).map(|n| n.name.as_slice())
    }

    /// The character style a style definition names directly.
    #[must_use]
    pub fn char_style_of(&self, style: &StyleDef) -> Option<&CharStyle> {
        self.characters.get(usize::try_from(style.char_style_id).ok()?)
    }
}

const MIN_STYLE_RECORD: usize = 28;

fn i16_at(r: &ByteReader, at: usize) -> Option<i16> {
    r.u16_at(at).map(|v| i16::from_be_bytes(v.to_be_bytes()))
}

/// Decodes the lists; a list whose records do not validate is left empty.
pub fn parse_style_sheet(zone: &StyleZone, generation: Generation) -> StyleSheet {
    let styles = zone.list(*b"STYL");
    let lookup = zone.list(*b"LKUP");
    let names = zone.list(*b"NAME");
    let graphics = zone.list(*b"GRPH");
    StyleSheet {
        styles: styles.and_then(parse_styles).unwrap_or_default(),
        lookup: lookup
            .and_then(|list| {
                list.records
                    .iter()
                    .map(|r| i16_at(&ByteReader::new(r), 0))
                    .collect()
            })
            .unwrap_or_default(),
        names: names.and_then(parse_names).unwrap_or_default(),
        graphics: graphics
            .and_then(|list| list.records.iter().map(|r| parse_graph_style(r)).collect())
            .unwrap_or_default(),
        characters: zone
            .list(*b"CHAR")
            .map(|list| parse_char_styles(list, generation))
            .unwrap_or_default(),
        ksen: zone
            .list(*b"KSEN")
            .and_then(|list| list.records.iter().map(|r| parse_ksen(r)).collect())
            .unwrap_or_default(),
    }
}

fn parse_styles(list: &RecordList) -> Option<Vec<StyleDef>> {
    list.records
        .iter()
        .map(|record| {
            if record.len() < MIN_STYLE_RECORD {
                return None;
            }
            let r = ByteReader::new(record);
            let long = record.len() >= 30;
            Some(StyleDef {
                char_style_id: i16_at(&r, 18)?,
                cell_format_id: i16_at(&r, 20)?,
                ruler_id: i16_at(&r, 24)?,
                graphic_id: i16_at(&r, 22)?,
                name_id: i16_at(&r, if long { 28 } else { 26 })?,
                parent_id: i16_at(&r, 16)?,
                ksen_id: if long { i16_at(&r, 26)? } else { -1 },
            })
        })
        .collect()
}

fn parse_names(list: &RecordList) -> Option<Vec<StyleName>> {
    list.records
        .iter()
        .map(|record| {
            let r = ByteReader::new(record);
            let name = if record.len() > 4 {
                let len = usize::from(r.u8_at(2)?);
                r.slice(3, len)?.to_vec()
            } else {
                Vec::new()
            };
            Some(StyleName {
                lookup_id: i16_at(&r, 0)?,
                name,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{parse_names, parse_styles, RecordList};

    #[test]
    fn a_style_record_too_short_drops_the_list_and_short_names_are_empty() {
        let short = [0u8; 10];
        let list = RecordList {
            header: &[],
            records: vec![&short[..]],
        };
        assert!(parse_styles(&list).is_none());
        let bare = [0u8, 7, 0, 0];
        let boxed = [0u8, 8, 3, b'B', b'o', b'x'];
        let names = parse_names(&RecordList {
            header: &[],
            records: vec![&bare[..], &boxed[..]],
        })
        .unwrap();
        assert_eq!((names[0].lookup_id, names[0].name.as_slice()), (7, &b""[..]));
        assert_eq!((names[1].lookup_id, names[1].name.as_slice()), (8, &b"Box"[..]));
    }
}
