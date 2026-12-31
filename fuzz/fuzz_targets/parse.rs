//! Feeds arbitrary bytes to `clarisworks::parse` and every accessor that
//! interprets the parsed model. Any panic, overflow or hang is a bug.
#![no_main]

use clarisworks::{parse, Encoding};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|bytes: &[u8]| {
    let Ok(doc) = parse(bytes) else {
        return;
    };
    let _ = doc.plain_text(Encoding::MacRoman);
    for picture in &doc.pictures {
        let _ = (picture.width(), picture.height());
    }
    for bitmap in &doc.bitmaps {
        let _ = bitmap.to_rgba();
    }
    for program in &doc.postscript {
        let _ = program.bounding_box();
    }
    // A clip-art library (`CWLi`): its contact sheet places every entry's objects.
    if doc.is_library() {
        let _ = doc.layout();
    }
});
