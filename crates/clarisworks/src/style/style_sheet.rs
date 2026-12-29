//! Named styles of v4–6 (STYL zone lists `STYL`, `LKUP`, `NAME`, `GRPH`).
//!
//! Text refers to styles through a lookup id: `LKUP` record *i* holds the
//! index of the style definition. A definition (28 bytes, 30 in v6 with an
//! extra word before the name id) names, among others, its ruler and its
//! name. `NAME` records: lookup id i16, then (records over 4 bytes) a
//! Pascal name. Source: libmwaw `ClarisWksStyleManager::readStylesDef`,
//! `readLookUp`, `readStyleNames`; layout in `docs/format/styles.md`.

use super::graph_style::{parse_graph_style, GraphStyle};
use super::record_list::RecordList;
use crate::byte_reader::ByteReader;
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
}

const MIN_STYLE_RECORD: usize = 28;

fn i16_at(r: &ByteReader, at: usize) -> Option<i16> {
    r.u16_at(at).map(|v| i16::from_be_bytes(v.to_be_bytes()))
}

/// Decodes the three lists; a list whose records do not validate is left empty.
pub fn parse_style_sheet(
    styles: Option<&RecordList>,
    lookup: Option<&RecordList>,
    names: Option<&RecordList>,
    graphics: Option<&RecordList>,
) -> StyleSheet {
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
            let name_at = if record.len() >= 30 { 28 } else { 26 };
            Some(StyleDef {
                char_style_id: i16_at(&r, 18)?,
                cell_format_id: i16_at(&r, 20)?,
                ruler_id: i16_at(&r, 24)?,
                graphic_id: i16_at(&r, 22)?,
                name_id: i16_at(&r, name_at)?,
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
