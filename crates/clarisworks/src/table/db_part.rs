//! The parts of a database layout (header, body, summaries, footer): kind byte, sort
//! field and height. Layout: `docs/format/database.md`.

use serde::Serialize;

/// What a layout part prints.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum PartKind {
    /// Once at the top of every page.
    Header,
    /// A grand summary before the records.
    LeadingGrandSummary,
    /// A sub-summary before each group of records sorted by a field.
    LeadingSubSummary,
    /// Once per record.
    Body,
    /// A sub-summary after each group of records.
    TrailingSubSummary,
    /// A grand summary after the records.
    TrailingGrandSummary,
    /// Once at the bottom of every page.
    Footer,
    /// A kind byte with no known meaning.
    Unknown(u8),
}

impl PartKind {
    pub(crate) fn from_byte(byte: u8) -> PartKind {
        match byte {
            1 => PartKind::Header,
            2 => PartKind::LeadingGrandSummary,
            3 => PartKind::LeadingSubSummary,
            4 => PartKind::Body,
            5 => PartKind::TrailingSubSummary,
            6 => PartKind::TrailingGrandSummary,
            7 => PartKind::Footer,
            other => PartKind::Unknown(other),
        }
    }
}

/// One horizontal band of a layout, top to bottom in stored order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct LayoutPart {
    /// What the part prints.
    pub kind: PartKind,
    /// The byte after the kind (a sub-summary's sort field; flags otherwise).
    pub key: u8,
    /// Height in points.
    pub height: u16,
}

#[cfg(test)]
mod tests {
    use super::PartKind;

    #[test]
    fn kind_bytes_one_to_seven_go_down_the_page() {
        let kinds: Vec<PartKind> = (0u8..=8).map(PartKind::from_byte).collect();
        assert_eq!(
            kinds,
            [
                PartKind::Unknown(0),
                PartKind::Header,
                PartKind::LeadingGrandSummary,
                PartKind::LeadingSubSummary,
                PartKind::Body,
                PartKind::TrailingSubSummary,
                PartKind::TrailingGrandSummary,
                PartKind::Footer,
                PartKind::Unknown(8),
            ]
        );
    }
}
