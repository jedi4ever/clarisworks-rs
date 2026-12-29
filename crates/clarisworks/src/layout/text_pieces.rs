//! A text zone's characters with what its tokens show inline: groups
//! anchored in the text at their character position, and footnotes,
//! which libmwaw's text output marks `[n]` in place and prints, again
//! after `[n]`, once the paragraph ends (`ClarisWksText::sendText`,
//! librevenge's text generator).

use crate::layout::picture_rules::group_as_picture;
use crate::layout::reading_order::Sender;
use crate::TokenKind;
use std::ops::Range;

/// One piece of the plain text, in reading order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TextPiece {
    /// A slice of one text zone's bytes.
    Zone {
        /// The text zone.
        zone_id: u16,
        /// Byte range in the zone's text.
        range: Range<usize>,
    },
    /// Text the converter adds (footnote marks).
    Literal(String),
    /// A mail-merge field's name (document encoding), printed `«name»`.
    Field(Vec<u8>),
    /// A line break between zones sent one after the other (collapses
    /// with a line break already there; none inside inline graphics).
    Break,
}

const PARAGRAPH_END: u8 = b'\r';

impl Sender<'_, '_> {
    /// Gives the text of zone `id`, with its inline zones, footnotes and fields.
    pub fn emit(&mut self, id: u16) {
        let Some(frame) = self.graph.texts.get(&id) else {
            return;
        };
        if !self.consumed.insert(id) {
            return;
        }
        if self.inline == 0 {
            self.order.push(TextPiece::Break);
        }
        let text = &frame.text;
        let mut tokens: Vec<_> = frame.tokens.iter().collect();
        tokens.sort_by_key(|t| t.position);
        let mut cursor = 0;
        let mut pending: Vec<(u32, u16)> = Vec::new();
        for token in tokens {
            let at = usize::try_from(token.position)
                .unwrap_or(usize::MAX)
                .clamp(cursor, text.len());
            cursor = self.flush_notes(id, text, cursor, at, &mut pending);
            self.order.push(TextPiece::Zone {
                zone_id: id,
                range: cursor..at,
            });
            cursor = at;
            self.inline += 1;
            match &token.kind {
                TokenKind::Graphic { zone_id } if self.graph.groups.contains_key(zone_id) => {
                    if group_as_picture(self.graph, *zone_id, 0) {
                        self.consume(*zone_id);
                    } else {
                        self.send_group(*zone_id, 1);
                    }
                }
                TokenKind::Graphic { zone_id } if self.graph.texts.contains_key(zone_id) => {
                    self.emit(*zone_id);
                }
                TokenKind::Footnote { zone_id } if self.graph.texts.contains_key(zone_id) => {
                    self.notes += 1;
                    self.order.push(TextPiece::Literal(format!("[{}]", self.notes)));
                    pending.push((self.notes, *zone_id));
                }
                TokenKind::Field { name } => self.order.push(TextPiece::Field(name.clone())),
                _ => {}
            }
            self.inline -= 1;
        }
        cursor = self.flush_notes(id, text, cursor, text.len(), &mut pending);
        self.order.push(TextPiece::Zone {
            zone_id: id,
            range: cursor..text.len(),
        });
        self.write_notes(&mut pending);
    }

    /// Writes the text up to the end of the paragraph holding `cursor`,
    /// then the pending notes, if that paragraph ends before `limit`.
    fn flush_notes(
        &mut self,
        id: u16,
        text: &[u8],
        cursor: usize,
        limit: usize,
        pending: &mut Vec<(u32, u16)>,
    ) -> usize {
        if pending.is_empty() {
            return cursor;
        }
        let Some(end) = text[cursor..limit].iter().position(|&b| b == PARAGRAPH_END) else {
            return cursor;
        };
        let end = cursor + end + 1;
        self.order.push(TextPiece::Zone {
            zone_id: id,
            range: cursor..end,
        });
        self.write_notes(pending);
        end
    }

    fn write_notes(&mut self, pending: &mut Vec<(u32, u16)>) {
        if pending.is_empty() {
            return;
        }
        for (number, zone) in std::mem::take(pending) {
            self.order.push(TextPiece::Break);
            self.order.push(TextPiece::Literal(format!("[{number}] ")));
            self.inline += 1;
            self.emit(zone);
            self.inline -= 1;
        }
        self.order.push(TextPiece::Break);
    }
}
