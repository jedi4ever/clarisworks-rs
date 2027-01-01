//! Feeds arbitrary bytes to `clarisworks::parse_with` under the default limits and writes
//! every document that parses as DOCX, and its tables as XLSX (ADR 0078). Any panic,
//! overflow or hang is a bug.
#![no_main]

use clarisworks::{parse_with, Limits};
use clarisworks_office::OfficeOptions;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|bytes: &[u8]| {
    let Ok(doc) = parse_with(bytes, &Limits::default()) else {
        return;
    };
    let options = OfficeOptions::default();
    let _ = clarisworks_office::docx(&doc, &options);
    let _ = clarisworks_office::xlsx(&doc, &options);
});
