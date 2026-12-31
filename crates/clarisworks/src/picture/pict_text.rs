//! The text a version 2 PICT draws with QuickDraw's text opcodes (`LongText`, `DHText`,
//! `DVText`, `DHDVText`), with the font, size, face and colour in force at each, so a
//! renderer can draw it as text instead of pixels (ADR 0068). Public `Family and Friends
//! List` keeps its notes layout as such a picture; AppleWorks prints its strings as text
//! (the `LaserWriter`'s PostScript shows them with `S` and `:M`).
//!
//! Positions are in the picture's own coordinates (its frame's), each text's baseline start:
//! `LongText` sets the location, `DHText`/`DVText`/`DHDVText` move it from the previous
//! text's location, and `Origin` shifts the coordinates of what follows. A `DHText` (or
//! `DHDVText` without vertical move) continues the line: the `LaserWriter` draws it where the
//! previous string ended in its own font, not at the stored offset (`Family and Friends
//! List`: 94 points stored, 81 printed), so such runs are marked `continues`.

use super::pict_walk::{walk_v2, PictOp};
use crate::byte_reader::ByteReader;

const FONT_NAME: u16 = 0x002c;

/// One string a picture draws.
#[derive(Debug, Clone, PartialEq)]
pub struct PictTextRun {
    /// Baseline start, horizontal, in picture coordinates.
    pub h: f32,
    /// Baseline, vertical, in picture coordinates.
    pub v: f32,
    /// Drawn where the previous run ended (same line).
    pub continues: bool,
    /// The characters (Mac Roman bytes).
    pub text: Vec<u8>,
    /// The font: its name when the picture names it (`FontName`), else its number.
    pub font_name: Option<String>,
    /// The QuickDraw font number (`TxFont`).
    pub font_id: i16,
    /// Size in points (`TxSize`; 0 means 12).
    pub size: u16,
    /// QuickDraw face bits (`TxFace`): bold 1, italic 2, underline 4, outline 8, shadow 16.
    pub face: u8,
    /// Foreground colour (`RGBFgCol`), 16 bits a channel.
    pub color: [u16; 3],
}

/// The text of a picture, and the picture with its text opcodes made inert.
#[derive(Debug, Clone, PartialEq)]
pub struct PictText {
    /// The strings in drawing order.
    pub runs: Vec<PictTextRun>,
    /// The picture with every text and `FontName` opcode turned into a reserved opcode of the
    /// same length (`0x0024`, skipped by decoders), for drawing the rest as pixels. (The raster
    /// decoder rejects ClarisWorks's `FontName` opcodes: `docs/learnings/oxideav-pict-bug.md`.)
    pub without_text: Vec<u8>,
}

/// The text a version 2 picture draws; `None` when it draws none or does not walk to its
/// end opcode.
#[must_use]
pub fn pict_text(pict: &[u8]) -> Option<PictText> {
    let ops = walk_v2(pict)?;
    let reader = ByteReader::new(pict);
    let mut state = State::default();
    let mut runs = Vec::new();
    let mut without_text = pict.to_vec();
    for op in &ops {
        if let Some(run) = state.apply(&reader, op) {
            runs.push(run);
            make_inert(&mut without_text, op)?;
        } else if op.opcode == FONT_NAME {
            make_inert(&mut without_text, op)?;
        }
    }
    (!runs.is_empty()).then_some(PictText { runs, without_text })
}

/// Text state while walking.
#[derive(Default)]
struct State {
    origin: (i32, i32),
    location: (i32, i32),
    drawn: bool,
    font_id: i16,
    size: u16,
    face: u8,
    color: [u16; 3],
    names: Vec<(i16, String)>,
}

impl State {
    /// Applies `op`; for a text opcode, the run it draws.
    fn apply(&mut self, reader: &ByteReader, op: &PictOp) -> Option<PictTextRun> {
        let at = op.data;
        let byte = |offset: usize| reader.u8_at(at + offset).map(i32::from);
        let word = |offset: usize| reader.i16_at(at + offset);
        let (dh, dv, text_at) = match op.opcode {
            0x0003 => return self.set(|s| s.font_id = word(0).unwrap_or(0)),
            0x0004 => return self.set(|s| s.face = reader.u8_at(at).unwrap_or(0)),
            0x000d => return self.set(|s| s.size = reader.u16_at(at).unwrap_or(0)),
            0x000c => {
                let (h, v) = (word(0).unwrap_or(0), word(2).unwrap_or(0));
                return self.set(|s| s.origin = (s.origin.0 + i32::from(h), s.origin.1 + i32::from(v)));
            }
            0x001a => {
                let channel = |i: usize| reader.u16_at(at + 2 * i).unwrap_or(0);
                return self.set(|s| s.color = [channel(0), channel(1), channel(2)]);
            }
            FONT_NAME => return self.set(|s| s.name_font(reader.slice(at, op.len).unwrap_or(&[]))),
            0x0028 => {
                let (v, h) = (word(0).map(i32::from), word(2).map(i32::from));
                self.location = (h.unwrap_or(0), v.unwrap_or(0));
                (0, 0, 4)
            }
            0x0029 => (byte(0).unwrap_or(0), 0, 1),
            0x002a => (0, byte(0).unwrap_or(0), 1),
            0x002b => (byte(0).unwrap_or(0), byte(1).unwrap_or(0), 2),
            _ => return None,
        };
        let continues = op.opcode != 0x0028 && dv == 0 && dh != 0 && self.drawn;
        self.location = (self.location.0 + dh, self.location.1 + dv);
        self.drawn = true;
        let count = reader.u8_at(at + text_at)?;
        let text = reader.slice(at + text_at + 1, usize::from(count))?.to_vec();
        let name = self
            .names
            .iter()
            .find(|(id, _)| *id == self.font_id)
            .map(|(_, n)| n.clone());
        let point = |value: i32| i16::try_from(value).ok().map(f32::from);
        Some(PictTextRun {
            h: point(self.location.0 - self.origin.0)?,
            v: point(self.location.1 - self.origin.1)?,
            continues,
            text,
            font_name: name,
            font_id: self.font_id,
            size: self.size,
            face: self.face,
            color: self.color,
        })
    }

    fn set(&mut self, change: impl FnOnce(&mut Self)) -> Option<PictTextRun> {
        change(self);
        None
    }

    /// `FontName` (`data`, the opcode's own bytes): length word, the font number, then its
    /// name as a Pascal string. A name running past the opcode names nothing.
    fn name_font(&mut self, data: &[u8]) {
        let reader = ByteReader::new(data);
        let (Some(id), Some(len)) = (reader.i16_at(2), reader.u8_at(4)) else {
            return;
        };
        if let Some(name) = reader.slice(5, usize::from(len)) {
            let name = crate::Encoding::MacRoman.decode(name);
            self.names.retain(|(known, _)| *known != id);
            self.names.push((id, name));
        }
    }
}

/// Turns a text opcode into reserved opcode `0x0024` (a length word, then that many bytes)
/// covering the same bytes, so the picture keeps its size and every other opcode.
fn make_inert(pict: &mut [u8], op: &PictOp) -> Option<()> {
    let len = u16::try_from(op.len.checked_sub(2)?).ok()?;
    pict.get_mut(op.data - 2..op.data)?.copy_from_slice(&[0x00, 0x24]);
    pict.get_mut(op.data..op.data + 2)?
        .copy_from_slice(&len.to_be_bytes());
    Some(())
}

#[cfg(test)]
#[path = "pict_text_test.rs"]
mod tests;
