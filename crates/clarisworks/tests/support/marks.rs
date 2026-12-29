//! Mark (`MARK`) fixtures: bookmarks, URL links and document links of a v5 file, listed in
//! the end table (layout in `docs/format/marks.md`).

use super::header;

/// Where a mark sits.
pub enum AnchorSpec {
    None,
    Text { zone: u32, start: u32, end: u32 },
    Object { zone: u32, index: u16 },
}

/// One mark of a list.
pub struct MarkSpec<'a> {
    pub id: u16,
    pub name: &'a [u8],
    /// Kind data: a URL, a 294-byte in-document link, or nothing for a bookmark.
    pub payload: Vec<u8>,
    pub anchor: AnchorSpec,
}

/// The 294 bytes of a link to bookmark `target` (id in bytes 290–291).
pub fn link_payload(target: u16) -> Vec<u8> {
    let mut out = vec![0u8; 294];
    out[290..292].copy_from_slice(&target.to_be_bytes());
    out
}

fn padded_name(name: &[u8]) -> Vec<u8> {
    let mut out = vec![0u8; 32];
    out[0] = name.len() as u8;
    out[1..=name.len()].copy_from_slice(name);
    out
}

/// One list: header (kind, two names) then its marks.
pub fn mark_list(kind: [u8; 4], marks: &[MarkSpec]) -> Vec<u8> {
    let mut out = b"MARK".to_vec();
    out.extend_from_slice(&2u16.to_be_bytes());
    out.extend_from_slice(&(marks.len() as u16).to_be_bytes());
    out.extend_from_slice(&kind);
    out.extend(padded_name(b"Links"));
    out.extend(padded_name(b"Link"));
    out.extend_from_slice(&[0, 0, 0x80, 0xc6, 0, 0, 0, 0]);
    for mark in marks {
        let mut item = vec![0u8; 22];
        item[0..2].copy_from_slice(&[0xff, 0xff]);
        item[16..18].copy_from_slice(&mark.id.to_be_bytes());
        item.extend(padded_name(mark.name));
        out.extend(item);
        out.extend_from_slice(&(mark.payload.len() as u32).to_be_bytes());
        out.extend_from_slice(&mark.payload);
        match mark.anchor {
            AnchorSpec::None => out.extend_from_slice(&[0u8; 8]),
            AnchorSpec::Text { zone, start, end } => {
                out.extend_from_slice(&2u16.to_be_bytes());
                for value in [zone, start, end] {
                    out.extend_from_slice(&value.to_be_bytes());
                }
            }
            AnchorSpec::Object { zone, index } => {
                out.extend_from_slice(&3u16.to_be_bytes());
                out.extend_from_slice(&zone.to_be_bytes());
                out.extend_from_slice(&index.to_be_bytes());
            }
        }
    }
    out
}

/// The `MARK` zone holding `lists`.
pub fn mark_zone(lists: &[Vec<u8>]) -> Vec<u8> {
    let mut body = b"MRKS".to_vec();
    body.extend_from_slice(&3u16.to_be_bytes());
    body.extend_from_slice(&(lists.len() as u16).to_be_bytes());
    body.extend_from_slice(&[0, 0, 0, 0, 0, 0x10, 0, 0, 0xff, 0xff, 0, 0, 0, 0x0c, 0, 4, 0, 2]);
    body.extend_from_slice(b"MOBJ");
    for list in lists {
        body.extend_from_slice(list);
    }
    let mut out = b"MARK".to_vec();
    out.extend_from_slice(&(body.len() as u32).to_be_bytes());
    out.extend(body);
    out
}

/// A word-processing file of `generation` whose end table lists `zone` as `MARK`.
pub fn file_with_marks(generation: u8, zone: &[u8]) -> Vec<u8> {
    let mut out = header(generation, 1, 0x600);
    let zone_at = out.len();
    out.extend_from_slice(zone);
    let table_at = out.len();
    out.extend_from_slice(b"ETBL");
    out.extend_from_slice(&(2u32 * 8 + 16).to_be_bytes());
    out.extend_from_slice(b"MARK");
    out.extend_from_slice(&(zone_at as u32).to_be_bytes());
    out.extend_from_slice(b"ETBL");
    out.extend_from_slice(&(table_at as u32).to_be_bytes());
    out.extend_from_slice(&[0xff, 0xfe, 0xfd, 0xfc, 0xfb, 0xfa, 0xf9, 0xf8]);
    out.extend_from_slice(&[0xf7, 0xf6, 0xf5, 0xf4, 0xf3, 0xf2, 0xf1, 0xf0]);
    out
}
