//! Style inheritance: every v4–6 style definition names the style it is based on (+16, a
//! lookup id; -1 for a root). Named paragraph styles (Body, Header, …) are based on Default;
//! the unnamed styles text runs and paragraphs point to are based on a named style or on
//! another unnamed one. Corpus (public, 11,729 definitions): every parent resolves, no chain
//! has a cycle, the longest is 3 steps. The walk still stops at a cycle and after
//! [`MAX_STYLE_DEPTH`] steps, as a hostile file could loop.

use super::char_style::CharStyle;
use super::style_sheet::{StyleDef, StyleSheet};

/// Most parent steps followed (corpus maximum: 3).
pub const MAX_STYLE_DEPTH: usize = 16;

impl StyleSheet {
    /// The style a lookup id points to, then the styles it is based on, nearest first, as
    /// `(lookup id, definition)`; stops at a root, an unresolved parent, a cycle or after
    /// [`MAX_STYLE_DEPTH`] steps. Empty when the lookup id itself does not resolve.
    #[must_use]
    pub fn chain(&self, lookup_id: i16) -> Vec<(i16, &StyleDef)> {
        let mut chain: Vec<(i16, &StyleDef)> = Vec::new();
        let mut id = lookup_id;
        while chain.len() <= MAX_STYLE_DEPTH {
            let Some(style) = self.style(id) else { break };
            if chain.iter().any(|(seen, _)| *seen == id) {
                break;
            }
            chain.push((id, style));
            id = style.parent_id;
            if id < 0 {
                break;
            }
        }
        chain
    }

    /// The name of the nearest named style in the chain (the style itself or the named
    /// style it is based on), e.g. "Body" for the unnamed style of a Body paragraph.
    #[must_use]
    pub fn inherited_name(&self, lookup_id: i16) -> Option<&[u8]> {
        self.chain(lookup_id)
            .iter()
            .find_map(|(id, _)| self.style_name(*id))
    }

    /// The character style of the nearest style in the chain that names one.
    #[must_use]
    pub fn inherited_char_style(&self, lookup_id: i16) -> Option<&CharStyle> {
        self.chain(lookup_id)
            .iter()
            .find_map(|(_, style)| self.char_style_of(style))
    }
}

#[cfg(test)]
#[path = "style_chain_test.rs"]
mod tests;
