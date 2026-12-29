# 0002. A clean parser of our own, not a port of libmwaw

Status: accepted (2026-12-29)

## Context

libmwaw (C++, ~40k lines for ClarisWorks plus shared code) is the only complete decoder, but it
is built as a document *writer* (librevenge callbacks): it does not expose a file model, raw
offsets or unknown bytes. Goals here are a structured JSON model, WebAssembly, memory safety on
untrusted archives and room to fill gaps (frames, charts, v4–6 formulas).

## Decision

Write a new parser with its own design and its own code. No libmwaw code is translated or
copied. Format facts (offsets, sizes, flag bits) come from:

1. published notes (Old File Viewer's byte layout, teacurran's `docs/index.adoc`),
2. black-box observation of libmwaw: its converted output (the differential oracle, ADR 0003)
   and its full-debug dumps, which print each structure's offset, fields and bytes,
3. our own byte-level experiments on the corpus and, later, on files we generate with the
   original ClarisWorks 5.

Where a fact was first seen in libmwaw, `docs/format/` names the libmwaw function as a
citation; the fact is then checked on the corpus before it is relied on.

## Consequences

The model, names and structure are ours, and the project can choose its own license
(ADR 0006). Facts are verified rather than inherited, so libmwaw's bugs are not carried over.
It is slower than transcription for areas libmwaw already decodes (formulas, graphics).
