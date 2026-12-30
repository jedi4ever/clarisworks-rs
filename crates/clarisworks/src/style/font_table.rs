//! Font names. Character runs store a font id: in v1–3 a Mac font number,
//! in v4–6 an index into the document's font-name table.
//!
//! - v4–6: the `FNTM` list of the STYL zone, 68-byte records: font number
//!   u16, script u16, Pascal name (OFV "Character runs and the font table";
//!   libmwaw `ClarisWksStyleManager::readFontNames(N, dataSize)`).
//! - v1–3: an optional top-level zone, the `FNTM` tag then an exact record
//!   list of 72-byte records: font number u16, script u16, two unknown
//!   words, Pascal name (libmwaw `readFontNames()`; corpus: 3 files).
//!
//! Layout in `docs/format/styles.md`.

use super::record_list::{read_record_list, RecordList};
use crate::byte_reader::ByteReader;
use serde::Serialize;

/// One entry of the font table.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FontName {
    /// First word as stored: the Mac font number (`21` Helvetica, `3`
    /// Geneva) per OFV; libmwaw calls it the name encoding in v4–6, and
    /// numbers from `0x4000` on mark non-Roman fonts (`FontEncoding`).
    pub id: u16,
    /// Second word as stored (meaning unknown; usually 2 in v4–6).
    pub script: u16,
    /// Raw name bytes, in the font's script encoding (usually Mac Roman).
    pub name: Vec<u8>,
}

/// Decodes the v4–6 style-zone font list. All records must validate,
/// because runs address the table by position.
pub fn parse_style_font_names(list: &RecordList) -> Option<Vec<FontName>> {
    list.records.iter().map(|record| font_name(record, 4)).collect()
}

const ZONE_RECORD_SIZE: usize = 72;

/// Every valid top-level `FNTM` zone of a v1–3 file, entries in file order.
pub fn find_zone_font_names(reader: &ByteReader) -> Vec<FontName> {
    let mut fonts = Vec::new();
    for tag in reader.find_tags(*b"FNTM") {
        let Some(list) = read_record_list(reader, tag + 4, true) else {
            continue;
        };
        if list.records.first().is_some_and(|r| r.len() != ZONE_RECORD_SIZE) {
            continue;
        }
        if let Some(names) = list
            .records
            .iter()
            .map(|r| font_name(r, 8))
            .collect::<Option<Vec<_>>>()
        {
            fonts.extend(names);
        }
    }
    fonts
}

/// Reads id, script and the Pascal name that starts at `name_at`.
fn font_name(record: &[u8], name_at: usize) -> Option<FontName> {
    let reader = ByteReader::new(record);
    let len = usize::from(reader.u8_at(name_at)?);
    Some(FontName {
        id: reader.u16_at(0)?,
        script: reader.u16_at(2)?,
        name: reader.slice(name_at + 1, len)?.to_vec(),
    })
}

/// Names of the classic Mac font numbers (Inside Macintosh: Text, Font
/// Manager constants). Number 1 is the application font, Geneva by default.
#[must_use]
pub fn mac_font_name(number: u16) -> Option<&'static [u8]> {
    let name: &[u8] = match number {
        0 => b"Chicago",
        1 | 3 => b"Geneva",
        2 => b"New York",
        4 => b"Monaco",
        5 => b"Venice",
        6 => b"London",
        7 => b"Athens",
        8 => b"San Francisco",
        9 => b"Toronto",
        11 => b"Cairo",
        12 => b"Los Angeles",
        13 => b"Zapf Dingbats",
        14 => b"Bookman",
        15 => b"Helvetica Narrow",
        16 => b"Palatino",
        18 => b"Zapf Chancery",
        20 => b"Times",
        21 => b"Helvetica",
        22 => b"Courier",
        23 => b"Symbol",
        24 => b"Taliesin",
        33 => b"Avant Garde",
        34 => b"New Century Schoolbook",
        _ => return None,
    };
    Some(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn zone(records: &[&[u8]]) -> Vec<u8> {
        let mut body = Vec::new();
        for v in [u16::try_from(records.len()).unwrap(), 0xffff, 0, 72, 0, 1] {
            body.extend_from_slice(&v.to_be_bytes());
        }
        for record in records {
            let mut r = record.to_vec();
            r.resize(72, 0);
            body.extend_from_slice(&r);
        }
        let mut out = b"xxFNTM".to_vec();
        out.extend_from_slice(&u32::try_from(body.len()).unwrap().to_be_bytes());
        out.extend_from_slice(&body);
        out
    }

    #[test]
    fn reads_a_v1_font_zone() {
        let bytes = zone(&[b"\0\x15\0\x8b\0\0\0\0\x05Arial", b"\0\x03\0\0\0\0\0\0\x06Geneva"]);
        let fonts = find_zone_font_names(&ByteReader::new(&bytes));
        assert_eq!(fonts.len(), 2);
        assert_eq!(
            (fonts[0].id, fonts[0].script, &fonts[0].name[..]),
            (21, 0x8b, &b"Arial"[..])
        );
        for len in 0..bytes.len() {
            assert_eq!(find_zone_font_names(&ByteReader::new(&bytes[..len])).len(), 0);
        }
    }

    #[test]
    fn rejects_a_name_longer_than_its_record() {
        assert!(font_name(b"\0\x15\0\x02\x09Helv", 4).is_none());
        assert_eq!(font_name(b"\0\x15\0\x02\x04Helv", 4).unwrap().name, b"Helv");
    }

    #[test]
    fn knows_the_classic_mac_fonts() {
        assert_eq!(mac_font_name(20), Some(&b"Times"[..]));
        assert_eq!(mac_font_name(999), None);
        let named = (0u16..=40).filter(|&n| mac_font_name(n).is_some()).count();
        assert_eq!(named, 24, "0-9, 11-16, 18, 20-24, 33 and 34");
        assert_eq!(mac_font_name(1), mac_font_name(3));
        assert_eq!(mac_font_name(13), Some(&b"Zapf Dingbats"[..]));
        assert_eq!(mac_font_name(34), Some(&b"New Century Schoolbook"[..]));
        assert_eq!(mac_font_name(10), None);
    }

    #[test]
    fn skips_zones_whose_records_are_not_font_records() {
        let mut bytes = zone(&[b"\0\x15\0\0\0\0\0\0\x05Arial"]);
        // A valid list of 71-byte records instead of 72: not a font zone.
        bytes[17] = 71;
        bytes[9] -= 1;
        bytes.truncate(bytes.len() - 1);
        assert_eq!(find_zone_font_names(&ByteReader::new(&bytes)), vec![]);
        // A name running past its record drops the whole zone.
        let bad = zone(&[b"\0\x15\0\0\0\0\0\0\x7fArial"]);
        assert_eq!(find_zone_font_names(&ByteReader::new(&bad)), vec![]);
    }
}
