//! Paragraph runs: the first block after a text `DSET` zone. Each entry
//! says from which character on a paragraph format applies: start u32,
//! reference i16, and (v2+) a flags word: 6 bytes per entry in v1, 8
//! later. Source: libmwaw `ClarisWksText::readParagraphs`; layout in
//! `docs/format/styles.md`.

use crate::byte_reader::ByteReader;
use crate::Generation;
use serde::Serialize;

/// One paragraph run; it applies from `start` until the next run's start.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct ParagraphRun {
    /// Byte position in the frame's text.
    pub start: u32,
    /// As stored: a ruler index in v1–3, a style lookup id in v4–6.
    pub style_ref: i16,
    /// Index into `Document::rulers`, when the reference resolves.
    pub ruler_id: Option<u16>,
}

/// Bytes per paragraph-run entry.
fn entry_size(generation: Generation) -> usize {
    if generation == Generation::ClarisWorks1 {
        6
    } else {
        8
    }
}

/// Decodes a paragraph-run block; `None` when the size is not a multiple
/// of the entry size or the starts decrease. `ruler_id` is filled later,
/// once the rulers are known.
pub fn parse_paragraph_runs(body: &[u8], generation: Generation) -> Option<Vec<ParagraphRun>> {
    let size = entry_size(generation);
    if !body.len().is_multiple_of(size) {
        return None;
    }
    let reader = ByteReader::new(body);
    let mut runs: Vec<ParagraphRun> = Vec::with_capacity(body.len() / size);
    for offset in (0..body.len()).step_by(size) {
        let run = ParagraphRun {
            start: reader.u32_at(offset)?,
            style_ref: i16::from_be_bytes(reader.u16_at(offset + 4)?.to_be_bytes()),
            ruler_id: None,
        };
        if runs.last().is_some_and(|prev| run.start < prev.start) {
            return None;
        }
        runs.push(run);
    }
    Some(runs)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_v1_and_later_entry_sizes() {
        let v1 = [0, 0, 0, 0, 0, 4, 0, 0, 0, 2, 0, 0];
        let runs = parse_paragraph_runs(&v1, Generation::ClarisWorks1).unwrap();
        assert_eq!((runs[1].start, runs[1].style_ref, runs[1].ruler_id), (2, 0, None));
        let v5 = [0, 0, 0, 3, 0xff, 0xff, 0, 0];
        assert_eq!(
            parse_paragraph_runs(&v5, Generation::ClarisWorks5).unwrap()[0].style_ref,
            -1
        );
        assert!(parse_paragraph_runs(&v5[..6], Generation::ClarisWorks5).is_none());
    }

    #[test]
    fn rejects_decreasing_starts() {
        let body = [0, 0, 0, 5, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0];
        assert!(parse_paragraph_runs(&body, Generation::AppleWorks6).is_none());
    }
}
