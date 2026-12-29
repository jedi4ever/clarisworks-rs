# 0006. License: MIT OR Apache-2.0

Status: accepted (2026-12-29)

## Context

The parser is written from scratch (ADR 0002); no third-party code is included. File-format
facts are not copyrightable, and the corpus is not distributed (ADR 0004).

## Decision

License the project as `MIT OR Apache-2.0`, the usual Rust ecosystem choice.

## Consequences

Anyone can embed the crate, including in closed applications and browsers. Contributors must
not paste code from libmwaw or other copyleft projects; AGENTS.md states this.
