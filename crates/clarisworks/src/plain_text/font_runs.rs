//! Decoding text run by run: bytes in a Symbol-font run are Symbol
//! characters, everything else is in the document encoding (libmwaw
//! `MWAWFontConverter`; `docs/format/styles.md`, Font encodings).

use super::Renderer;
use crate::style::decode_symbol;
use crate::TextFrame;

impl Renderer<'_> {
    /// `frame.text[from..to]`, decoded per character run.
    pub(super) fn decode_span(&self, frame: &TextFrame, from: usize, to: usize) -> String {
        let text = &frame.text[from..to];
        if self.symbol_fonts.is_empty() {
            return self.encoding.decode(text);
        }
        let mut out = String::new();
        let mut at = from;
        while at < to {
            let (symbol, end) = self.run_at(frame, at, to);
            let piece = &frame.text[at..end];
            if symbol {
                out.push_str(&decode_symbol(piece, |b| self.encoding.decode(b)));
            } else {
                out.push_str(&self.encoding.decode(piece));
            }
            at = end;
        }
        out
    }

    /// Whether the run covering `at` uses a Symbol font, and where that
    /// run (or the span) ends.
    fn run_at(&self, frame: &TextFrame, at: usize, to: usize) -> (bool, usize) {
        let runs = &frame.runs;
        let index = runs.partition_point(|run| run.start as usize <= at);
        let symbol = index
            .checked_sub(1)
            .is_some_and(|i| self.symbol_fonts.contains(&runs[i].font_id));
        let end = runs
            .get(index)
            .map_or(to, |next| (next.start as usize).clamp(at + 1, to));
        (symbol, end)
    }
}

#[cfg(test)]
mod tests {
    use super::super::Renderer;
    use crate::{CharRun, Encoding, Face, FramePosition, TextFrame};

    fn run(start: u32, font_id: u16) -> CharRun {
        CharRun {
            start,
            font_id,
            face: Face(0),
            size: 12,
            color: None,
        }
    }

    #[test]
    fn symbol_runs_decode_as_greek_and_math() {
        let frame = TextFrame {
            offset: 0,
            zone_id: 1,
            position: FramePosition::Main,
            text: b"x = a-b, caf\x8e\r".to_vec(),
            runs: vec![run(0, 0), run(4, 3), run(7, 0)],
            tokens: vec![],
            paragraphs: vec![],
        };
        let frames = [frame];
        let mut renderer = Renderer::new(&frames, &[], Encoding::MacRoman).with_symbol_fonts(vec![3]);
        assert_eq!(
            super::super::frame::render(&mut renderer, &frames[0]),
            "x = α−β, café"
        );
    }
}
