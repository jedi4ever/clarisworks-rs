# 0006. License: MIT OR Apache-2.0

Status: superseded by [ADR 0048](0048-mit-licence-only.md) (2026-12-30)

## Context

The parser is written from scratch (ADR 0002); no third-party code is included. File-format
facts are not copyrightable, and the corpus is not distributed (ADR 0004).

## Decision

License the project as `MIT OR Apache-2.0`, the usual Rust ecosystem choice.

## Consequences

Anyone can embed the crate, including in closed applications and browsers. Contributors must
not paste code from libmwaw or other copyleft projects; AGENTS.md states this.

## Addendum (2026-12-29): copyright, AI authorship, notices

- Copyright holder: "Patrick Debois and clarisworks-rs contributors" (LICENSE-MIT, NOTICE).
  The licence stays `MIT OR Apache-2.0`.
- The project was written by AI agents under Patrick's direction and review. Some
  jurisdictions do not protect purely AI-generated work by copyright; NOTICE states that
  any such part is offered without restriction and the licences cover the rest. This keeps
  reuse simple either way and does not change what users may do.
- Binary copies (release archives, `web/dist`) ship LICENSE-MIT, LICENSE-APACHE, NOTICE,
  the fonts' OFL 1.1 text and THIRD-PARTY-LICENSES.md: the licence texts of the 94 crates
  compiled into `cwk` and the WebAssembly module, generated from the cargo registry by
  `tools/licenses/third_party.py` (`make licenses`). MIT, BSD and Apache-2.0 require these
  notices with binaries. `make deny` keeps every dependency on the permissive allow-list.
- Apple software used by the emulator tools is downloaded at run time and never
  redistributed; the corpus is not redistributed (ADR 0004).
