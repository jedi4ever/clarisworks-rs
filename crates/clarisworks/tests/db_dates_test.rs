//! Dates and times in generation 1–4 databases: the flag word, then an unnormalized 80-bit
//! extended number holding the value as a fixed-point count (exponent `0x402d`, the integer
//! bit clear: days, or the fraction of a day, times 2^17). `docs/format/tables.md`,
//! "Database values"; evidence: the `LibreOffice` files `ClarisWorks_DB_2.0` and `_DB_4.0`, whose
//! generation 5 and 6 copies store the same values as normal numbers.

mod support;

use clarisworks::{parse, Encoding};
use std::path::PathBuf;
use support::table::stored;
use support::table_db::database_document;

/// A generation 1–4 date or time value: size word (4 and later), flag word, then the
/// unnormalized extended number `0x402d` + 64-bit `count` (value = count / 2^17).
fn db_fixed(generation: u8, flag: u16, count: u64) -> Vec<u8> {
    let mut out = Vec::new();
    if generation >= 4 {
        out.extend_from_slice(&12u16.to_be_bytes());
    }
    out.extend_from_slice(&flag.to_be_bytes());
    out.extend_from_slice(&[0x40, 0x2d]);
    out.extend_from_slice(&count.to_be_bytes());
    out
}

#[test]
fn generation_1_and_4_dates_and_times_are_fixed_point_days() {
    let fields: [(&[u8], u8); 2] = [(b"date", 2), (b"time", 3)];
    for generation in [1u8, 2, 4] {
        let cells = vec![
            // 1/1/2004 is day 36525 from 1904; 3:00 is 1/8 of a day.
            stored(0, 0, db_fixed(generation, 0x8010, 36_525 << 17)),
            stored(1, 0, db_fixed(generation, 0x812c, 0x4000)),
            stored(0, 1, db_fixed(generation, 0x9fff, 36_555 << 17)),
            stored(1, 1, db_fixed(generation, 0x8006, 0x5555)),
        ];
        let doc = parse(&database_document(generation, &fields, &cells)).unwrap();
        assert_eq!(
            doc.databases[0].to_csv(Encoding::MacRoman),
            "date,time\n2004-01-01,03:00:00\n2004-01-31,04:00:00\n",
            "generation {generation}"
        );
    }
}

#[test]
fn a_fixed_point_zero_and_ten_zero_bytes_are_midnight() {
    let fields: [(&[u8], u8); 1] = [(b"time", 3)];
    // `ClarisWorks_DB_4.0` stores its 3:00 and 4:00 as ten zero bytes after the flag word.
    let mut zeros = db_fixed(4, 0x91c0, 0);
    zeros[4..6].fill(0);
    for value in [db_fixed(4, 0x8000, 0), zeros] {
        let doc = parse(&database_document(4, &fields, &[stored(0, 0, value)])).unwrap();
        assert_eq!(doc.databases[0].to_csv(Encoding::MacRoman), "time\n00:00:00\n");
    }
}

fn corpus() -> PathBuf {
    PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("tests run under cargo")).join("../../corpus")
}

#[test]
fn libreoffice_generation_1_and_4_databases_read_as_libmwaw_reads_them() {
    for name in ["calc__ClarisWorks_DB_2.0", "calc__ClarisWorks_DB_4.0"] {
        let path = corpus().join("files/libreoffice").join(name);
        let oracle = corpus().join("oracle/libreoffice").join(format!("{name}.txt"));
        let (Ok(bytes), Ok(oracle)) = (std::fs::read(path), std::fs::read(oracle)) else {
            eprintln!("skipped: {name} not in the corpus (run make corpus)");
            continue;
        };
        let squeezed = |text: &str| text.split_whitespace().collect::<String>();
        let ours = parse(&bytes).unwrap().plain_text(Encoding::MacRoman);
        assert_eq!(
            squeezed(&ours),
            squeezed(&String::from_utf8_lossy(&oracle)),
            "{name}"
        );
        assert!(ours.contains("01/31/2004"), "{name}: {ours}");
    }
}
