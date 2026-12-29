# 0017. Resource limits for untrusted input, a Kaitai spec, and optional supply-chain gates

Status: accepted (2026-12-29)

## Context

A study of other parsers (`docs/learnings/other-repos.md`) found three gaps.

- **No resource limits.** Scanning for `DSET` tags (ADR 0005) is safe against false frames but
  not against cost: a text chunk can hold another valid text zone, so nested frames copy the
  same bytes once per level. A 65 KB file built that way makes `parse` copy 31 MB of text
  (949 frames, about 470 times the input). Mature readers cap such things: image-rs `Limits`
  (512 MiB allocation budget), oxideav-pict `DecodeOptions` (checked before the canvas is
  allocated), calamine `MAX_CELLS`, Old File Viewer's documented bounds for this very format
  (32 MiB file, 4 MiB text, 4,096 zones), libmwaw's fuzzers (64 KiB inputs).
- **No machine-readable spec.** The format notes are prose; nothing checks them except our own
  parser.
- **Unchecked claims about the build.** `rust-version = "1.80"` was wrong (the CLI's
  `oxideav-pict` needs 1.95, `encoding_rs` 1.88), and the "permissive licences only" rule of
  ADR 0006 was not enforced for dependencies.

## Decision

- `clarisworks::Limits` (`non_exhaustive`, defaults: 512 MiB file (raised from 64 MiB: real AppleWorks 6 files with photos reach ~100 MB), 4,096 text frames, 16 MiB of
  text in total, 4,096 pictures; `Limits::unlimited()`) and `parse_with(bytes, &limits)`, which
  returns the same `Document` as `parse` within the caps and `LimitedParseError::Limit` as soon
  as one is passed. `probe(bytes)` answers "is this ours" from the header alone. `parse` stays
  unlimited for now so the parallel branches merge unchanged; once they land, `parse` becomes
  `parse_with(bytes, &Limits::default())` and the CLI and WASM build call it.
- `docs/format/clarisworks.ksy` describes the header, the end table (`ETBL`), the saved
  preview (`SNAP`) and text `DSET` zones in Kaitai Struct. `make ksy-check` compiles it to
  Python and compares it with `cwk json` on the whole corpus. Kaitai, not ImHex: its runtime is
  MIT and a `.ksy` compiles to several languages; the ImHex pattern collection is GPL-2.0.
- `deny.toml` + `make deny` (cargo-deny: permissive licences only, no unknown registries or
  git sources, no yanked crates, advisories) and `make msrv` (builds with the `rust-version`
  from `Cargo.toml`, now 1.95). The three are optional targets, because they need extra tools
  (cargo-deny, Java and the Kaitai compiler, rustup); they are not part of `make check`.

## Consequences

Callers handling files from strangers have a bounded entry point today; on the corpus
`parse_with` with the defaults equals `parse` for all 349 files (largest: 69 frames, 144 KB of
text, 18 pictures). New structures (tables, bitmaps, graphics) should add their own cap to
`Limits` and check it before allocating from a length read from the file.

The spec check found the first parser gap without libmwaw: 23 text zones in 14 files that the
spec reads but our parser drops, because their character-run block fails the run-order check
and the whole frame is rejected. libmwaw prints all 23 texts.
