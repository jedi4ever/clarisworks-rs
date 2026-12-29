//! One test per input `cargo fuzz run parse` (see `fuzz/`) found, rebuilt
//! with the synthetic builders. Each must parse without a panic and without
//! a huge allocation (checked through Linux's `VmPeak` where available).

mod support;

use clarisworks::parse;
use support::{document, text_frame, TextFrameSpec};

/// Peak virtual memory of this process in KiB, if `/proc` reports it.
fn peak_virtual_kib() -> Option<u64> {
    let status = std::fs::read_to_string("/proc/self/status").ok()?;
    let line = status.lines().find(|l| l.starts_with("VmPeak:"))?;
    line.split_whitespace().nth(1)?.parse().ok()
}

/// Parses `bytes` and fails if the parse reserved more than 256 MiB.
fn parse_within_memory(bytes: &[u8]) -> clarisworks::Document {
    let before = peak_virtual_kib();
    let doc = parse(bytes).unwrap();
    if let (Some(before), Some(after)) = (before, peak_virtual_kib()) {
        let grown_mib = after.saturating_sub(before) / 1024;
        assert!(grown_mib < 256, "parse reserved {grown_mib} MiB");
    }
    doc
}

#[test]
fn a_huge_character_count_does_not_reserve_memory() {
    // fuzz: oom-9fd09470 (malloc of 4211081226 bytes): a text zone whose
    // character count field was mutated to ~4 GB; the text buffer was
    // reserved from that field before the chunks were checked against it.
    let mut frame = text_frame(&TextFrameSpec::main(5, vec![b"Hi\0"]));
    frame[28..32].copy_from_slice(&0xfaff_ff09u32.to_be_bytes());
    let doc = parse_within_memory(&document(5, &[frame]));
    assert_eq!(doc.text_frames, vec![]);
}
