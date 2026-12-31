//! Stable-Rust stand-in for the cargo-fuzz target (`fuzz/`): deterministic
//! pseudo-random byte flips, overwritten length words, truncations and
//! splices over synthetic fixtures and, when present, a few corpus files.
//! Parsing must never panic, whatever the input.

mod support;

use clarisworks::{parse, Encoding};
use support::bitmap::{bitmap, BitmapSpec};
use support::pict::{embedded, pict_v1, pict_v2, preview};
use support::{text_frame, TextFrameSpec};

/// Corpus files used when `make corpus` has fetched them; skipped otherwise.
const CORPUS_FILES: &[&str] = &[
    "teacurran/drawing_6.2.9_osx.cwk",
    "infinite-mac/ClarisWorks Stationery__One-Fold BW",
    "infinite-mac/ClarisWorks Stationery___Home Tools Index",
    "infinite-mac/ClarisWorks Stationery__Annual Report",
];

/// xorshift64*: small, deterministic, good enough to pick offsets.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_f491_4f6c_dd1d)
    }

    fn below(&mut self, n: usize) -> usize {
        usize::try_from(self.next() % (n.max(1) as u64)).unwrap()
    }
}

fn synthetic_document() -> Vec<u8> {
    let mut bytes = support::header(6, 4, 512);
    bytes.extend(text_frame(&TextFrameSpec::main(6, vec![b"Hello\rworld\0"])));
    bytes.extend(embedded(&pict_v2(30, 20)));
    bytes.extend(embedded(&pict_v1(8, 8)));
    let palette: Vec<[u8; 3]> = (0..16u8).map(|v| [v, v, v]).collect();
    let spec = BitmapSpec {
        zone_id: 4,
        width: 5,
        height: 3,
        palette,
        pixels: vec![0x12; 12],
    };
    bytes.extend(bitmap(&spec));
    bytes.extend(embedded(
        b"%!PS-Adobe-2.0 EPSF-1.2\r%%BoundingBox: 0 0 9 9\rshowpage\r",
    ));
    bytes.extend(preview(&pict_v2(16, 16)));
    bytes
}

/// One random edit: flip bits, write a 32-bit value, truncate or splice.
fn mutate(rng: &mut Rng, input: &[u8]) -> Vec<u8> {
    let mut bytes = input.to_vec();
    for _ in 0..=rng.below(4) {
        if bytes.is_empty() {
            break;
        }
        let at = rng.below(bytes.len());
        match rng.below(5) {
            0 => bytes[at] ^= 1 << rng.below(8),
            1 => bytes[at] = u8::try_from(rng.below(256)).unwrap(),
            2 => {
                let value = [
                    0,
                    1,
                    0x7fff,
                    0xffff,
                    0xffff_ffff,
                    u32::try_from(rng.next() >> 32).unwrap(),
                ][rng.below(6)];
                let end = (at + 4).min(bytes.len());
                bytes[at..end].copy_from_slice(&value.to_be_bytes()[..end - at]);
            }
            3 => bytes.truncate(at.max(8)),
            _ => {
                let from = rng.below(bytes.len());
                let len = rng.below(64).min(bytes.len() - from);
                let chunk = bytes[from..from + len].to_vec();
                bytes.splice(at..at, chunk);
            }
        }
    }
    bytes
}

/// Parses and touches every accessor that interprets the model.
fn exercise(bytes: &[u8]) {
    let Ok(doc) = parse(bytes) else {
        return;
    };
    let _ = doc.plain_text(Encoding::MacRoman);
    for picture in &doc.pictures {
        let _ = (picture.width(), picture.height());
    }
    for found in &doc.bitmaps {
        assert_eq!(
            found.to_rgba().len(),
            found.width as usize * found.height as usize * 4
        );
    }
    for program in &doc.postscript {
        let _ = program.bounding_box();
    }
    if doc.is_library() {
        let _ = doc.layout();
    }
}

fn run_mutations(seed: u64, input: &[u8], rounds: usize) {
    let mut rng = Rng(seed);
    for _ in 0..rounds {
        exercise(&mutate(&mut rng, input));
    }
}

#[test]
fn mutated_synthetic_documents_never_panic() {
    let document = synthetic_document();
    let doc = parse(&document).unwrap();
    let found = (
        doc.text_frames.len(),
        doc.pictures.len(),
        doc.bitmaps.len(),
        doc.postscript.len(),
    );
    assert_eq!(found, (1, 3, 1, 1), "every structure is present before mutation");
    run_mutations(0x00c0_ffee, &document, 2000);
}

#[test]
fn mutated_libraries_never_panic() {
    let library = support::library::library(&support::library::three_entries());
    assert_eq!(parse(&library).unwrap().library.map(|l| l.entries.len()), Some(3));
    run_mutations(0x0b0b_0c1a, &library, 2000);
}

#[test]
fn mutated_corpus_files_never_panic() {
    let root =
        std::path::PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("tests run under cargo"))
            .join("../../corpus/files");
    for (seed, name) in (1u64..).zip(CORPUS_FILES) {
        if let Ok(bytes) = std::fs::read(root.join(name)) {
            run_mutations(seed, &bytes, 8);
        }
    }
}
