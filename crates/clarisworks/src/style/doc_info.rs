//! The `DocInfo` fields the page setup uses: header and footer zone ids at +16 and +20, pages
//! across and down at +30 and +32 (libmwaw `ClarisWksDocument::readDocInfo`;
//! `docs/format/page-setup.md`).

use crate::byte_reader::ByteReader;

#[derive(Clone, Copy)]
pub(super) struct DocInfo {
    pub(super) header_zone: Option<u16>,
    pub(super) footer_zone: Option<u16>,
    pub(super) pages_across: u16,
    pub(super) pages_down: u16,
}

/// Zone ids must not be negative and both page counts at least 1.
pub(super) fn read_doc_info(reader: &ByteReader, at: usize) -> Option<DocInfo> {
    let value = |field: usize| {
        reader
            .u16_at(at + field)
            .map(|v| i16::from_be_bytes(v.to_be_bytes()))
    };
    let zone = |id: i16| u16::try_from(id).ok().filter(|id| *id > 0);
    let (header, footer) = (value(16)?, value(20)?);
    let pages_across = u16::try_from(value(30)?).ok().filter(|n| *n >= 1)?;
    let pages_down = u16::try_from(value(32)?).ok().filter(|n| *n >= 1)?;
    if header < 0 || footer < 0 {
        return None;
    }
    Some(DocInfo {
        header_zone: zone(header),
        footer_zone: zone(footer),
        pages_across,
        pages_down,
    })
}
