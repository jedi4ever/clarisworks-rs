//! Plain text in libmwaw's reading order (`ClarisWksText::sendText`):
//! the body frame with footnote markers, footnote text after the
//! paragraph that cites it, merge fields as `«name»`, and the text boxes
//! of inline graphics in place. Rules: `docs/format/text-content.md`,
//! `docs/format/text-tokens.md`.

mod font_runs;
mod frame;
mod inline_graphic;

use crate::{Encoding, FramePosition, GroupObject, TextFrame, TokenKind, ZoneSummary};
use std::collections::BTreeSet;

/// Zone nesting deeper than this is not followed (guards against cycles).
const MAX_DEPTH: usize = 8;

/// Shared state while rendering one document.
pub struct Renderer<'a> {
    frames: &'a [TextFrame],
    zones: &'a [ZoneSummary],
    encoding: Encoding,
    /// Footnotes numbered so far.
    footnotes: u32,
    /// Zones being rendered right now, outermost first.
    open: Vec<u16>,
    /// Font ids whose runs hold Symbol-font characters.
    symbol_fonts: Vec<u16>,
}

impl<'a> Renderer<'a> {
    pub fn new(frames: &'a [TextFrame], zones: &'a [ZoneSummary], encoding: Encoding) -> Self {
        Renderer {
            frames,
            zones,
            encoding,
            footnotes: 0,
            open: Vec::new(),
            symbol_fonts: Vec::new(),
        }
    }

    /// Decodes runs in these fonts with the Symbol character set.
    pub fn with_symbol_fonts(mut self, font_ids: Vec<u16>) -> Self {
        self.symbol_fonts = font_ids;
        self
    }

    /// The body text, or, without a body, every frame that no token
    /// shows, joined in file order.
    pub fn document(&mut self) -> String {
        let frames = self.frames;
        if let Some(main) = frames.iter().find(|f| f.position == FramePosition::Main) {
            return self.frame(main);
        }
        let shown = self.zones_shown_by_tokens();
        frames
            .iter()
            .filter(|f| !shown.contains(&f.zone_id))
            .map(|f| self.frame(f))
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// The objects of the graphics group `zone_id` (empty if there is none).
    fn objects(&self, zone_id: u16) -> &'a [GroupObject] {
        let zones = self.zones;
        zones
            .iter()
            .find(|z| z.zone_id == zone_id)
            .map_or(&[], |z| z.objects.as_slice())
    }

    fn frame(&mut self, frame: &TextFrame) -> String {
        if self.open.len() >= MAX_DEPTH || self.open.contains(&frame.zone_id) {
            return String::new();
        }
        self.open.push(frame.zone_id);
        let text = frame::render(self, frame);
        self.open.pop();
        text
    }

    /// Every zone reachable from a footnote or graphic token.
    fn zones_shown_by_tokens(&self) -> BTreeSet<u16> {
        let mut pending: Vec<u16> = self
            .frames
            .iter()
            .flat_map(|f| &f.tokens)
            .filter_map(|t| match t.kind {
                TokenKind::Footnote { zone_id } | TokenKind::Graphic { zone_id } => Some(zone_id),
                _ => None,
            })
            .collect();
        let mut seen = BTreeSet::new();
        while let Some(zone_id) = pending.pop() {
            if seen.insert(zone_id) {
                pending.extend(self.objects(zone_id).iter().filter_map(|object| match object {
                    GroupObject::Zone { zone_id } => Some(*zone_id),
                    _ => None,
                }));
            }
        }
        seen
    }
}
