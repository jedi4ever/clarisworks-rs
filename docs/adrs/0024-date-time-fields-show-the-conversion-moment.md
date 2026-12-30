# 0024. Date and time fields show the moment of conversion; the clock is a render option

Status: accepted (2026-12-29); the date format is amended by ADR 0040 (`m/d/yy`, as
AppleWorks prints it)

## Context

ClarisWorks text can hold date (0x04) and time (0x05) fields. The file stores no value:
ClarisWorks shows the current date or time whenever the document is drawn or printed. libmwaw
sends a date field (no format) and a time field (`%H:%M`) to the document; its text output
prints nothing. 18 public and 98 private files use date fields (libmwaw census,
`docs/learnings/libmwaw-parity.md`); so far we printed nothing anywhere.

## Options

| | always empty | conversion moment, from the system clock inside the renderer | conversion moment, passed in by the caller |
|---|---|---|---|
| Looks like ClarisWorks' print-out | no | yes | yes |
| Deterministic tests, reproducible output | yes | no | yes (fixed value) |
| wasm32 (no system clock in `std`) | yes | panics or needs a JS dependency | the JS side may pass `Date` later |
| Local time zone | – | needs a time-zone crate in the renderer | only the CLI needs one |

## Decision

1. **Plain text stays empty** (`Document::plain_text`, `cwk text`), as libmwaw.
2. **PDF and HTML show the conversion moment** given in
   `clarisworks_render::RenderOptions { now: Option<ConversionTime> }` through
   `build_pages_with_options`, `render_pdf_with`, `render_html_with`. `None` (the default of
   `build_pages`, `render_pdf`, `render_html`, and so of the wasm build) leaves the fields
   empty. The moment is set for one build with a scoped thread-local
   (`build::field_clock::with_clock`, restored on drop, also by panic), so the text hooks read
   it without a new parameter through every layout function.
3. **Format:** the file stores none we can decode (libmwaw neither), and the document's region
   is unknown, so dates are written `d-m-yyyy` (`3-7-2026`) and times `HH:MM` (`09:05`,
   libmwaw's time pattern). When a field format is decoded later it takes precedence.
4. **The CLI passes the local time** of the machine (`cwk pdf`, `cwk html`, `cwk serve`), or the
   value of `CWK_NOW` (`2026-07-03T09:05:00` or `2026-07-03`) for reproducible output. Local
   time comes from `jiff` (=1.1.1, MIT OR Unlicense, pure Rust; features `std`, `tz-system`,
   `tzdb-zoneinfo`), in `cwk-cli` only: the core and renderer crates stay free of it.

## Consequences

- Converting the same file on two days gives two PDFs that differ in these fields, as two
  print-outs from ClarisWorks would; `CWK_NOW` makes them equal.
- Rendering tests fix the clock; nothing depends on the real date.
- A thread-local is hidden state: a renderer used from several threads gets each thread's own
  clock, which is what one build per thread needs.
