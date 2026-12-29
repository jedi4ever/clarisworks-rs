# 0019. `cwk serve`: the web viewer in the CLI, on a small hand-written HTTP server

Status: accepted (2026-12-29)

## Context

`tools/viewer/cwk_viewer.py` (standard-library Python) serves a folder of documents and runs
the `cwk` binary once per document and tab, caching the outputs on disk. It works, but it
needs Python plus a separately built `cwk`, starts a process per conversion, and only lists
files ending in `.cwk`, `.cws` or `.cwd`, while most Mac files have no extension. The user
wants the viewer inside the CLI: `cwk serve`, pure Rust, conversions in process, the same
pages and the same security rules.

The server only has to answer GET (and HEAD) on a private address: no TLS, no uploads, no
keep-alive, no streaming. The input it renders is untrusted (documents from old disks).

## Options for HTTP

| | `tiny_http` 0.12 | hand-written HTTP/1.1 on `std::net` |
|---|---|---|
| Licence, dependencies | MIT OR Apache-2.0; pulls `ascii`, `chunked_transfer`, `httpdate`, `log` | none |
| Threads | its task pool spawns a new thread whenever all threads are busy (`util/task_pool.rs`), so the thread count follows the number of open connections | fixed worker pool; a bounded queue, then 503 |
| Request size | header lines are read without a length cap (`client.rs` `read_next_line`) and kept in an unbounded `Vec` | the head is capped at 8 KiB (431 above), read with a 10 s timeout |
| Features we would not use | keep-alive, pipelining, chunked bodies, `Expect: 100-continue`, optional TLS | none |
| What we must write and test | glue | request-line parsing, response writing, the pool (about 370 lines, plus 140 lines of tests) |

## Decision

1. **Hand-written server** in `crates/cwk-cli/src/serve/http/` (`request`, `response`,
   `server`). One request per connection (`Connection: close`); request line must be
   `METHOD /target HTTP/1.0|1.1` with a printable ASCII target; GET and HEAD only (405 with
   `Allow` otherwise, 400 for anything malformed); the head is capped at 8 KiB and must arrive
   within 10 s; the body is never read. A fixed number of worker threads (`--workers`, default
   4) take connections from a bounded queue; when it is full the client gets 503 at once.
   Every handler call runs under `catch_unwind`, so a panic is a 500 for that request only.
   tiny_http would save little code but brings unbounded threads and header reads, which are
   exactly the limits a server for untrusted visitors needs; owning 370 lines of tested code is
   the smaller risk. No dependency is added, so `make deny` is unaffected.
2. **Same security rules as the Python viewer.** Refuse `0.0.0.0` / `::` unless
   `--allow-any-host`; every `p=` is percent-decoded, then refused if it has empty, `.` or `..`
   segments, a leading `/`, a backslash, control characters or a hidden segment; the real path
   (symlinks resolved) must lie under the canonical root; anything else is 404. Everything is
   HTML-escaped; the pages have no scripts. Headers on every response: CSP
   (`default-src 'none'; img-src 'self' data:; style-src 'unsafe-inline'; frame-src 'self';
   object-src 'self'` for HTML, `default-src 'none'` otherwise), `X-Content-Type-Options:
   nosniff`, `Referrer-Policy: no-referrer`, `X-Frame-Options: SAMEORIGIN`, `Cache-Control:
   no-store`. The log has method, route, status and time, never the query (file names).
3. **Conversions in process**, through the same functions the CLI commands use (now split
   into render-in-memory and write-to-disk). Documents are parsed with
   `parse_with(Limits::default())` (ADR 0017). Each conversion runs in its own thread, under
   `catch_unwind` (a panic becomes a failed step shown in the tab); the request waits at most
   30 s, then the page says "still converting" and the result is cached when it finishes. At
   most twice `--workers` conversions run at once. A thread cannot be stopped in Rust, so the
   time budget bounds the wait, not the work; the work is bounded by `Limits`.
4. **Memory cache**, least recently used by bytes (`--cache-mb`, default 256), keyed by
   (canonical path, modification time, size, step). Nothing is written to disk.
5. **Documents are recognised by content too**: a file is listed if its name ends in a
   document extension or its first bytes have `BOBO` at offset 4. The probe reads 512 bytes
   (enough for the kind byte, shown as a label) and is cached by (path, mtime, size).
6. **Document tab first**, as a sandboxed `<iframe>` of `/html`. Its HTML comes from one
   function, `serve::document_html::document_html(&Document, Encoding)`, which today shows a
   note, the saved preview and the text; when `clarisworks_render::render_html` lands its body
   becomes that one call.
7. **Retire `tools/viewer`** once `cwk serve` is deployed where the Python viewer runs. Until
   then both stay, and `docs/viewer.md` keeps a short section on the Python one.

Addendum: the viewer pages (index and file page, not `/html`) now load one static script of
their own for keyboard navigation; see ADR 0022.

## Consequences

- One binary does everything; no Python on the server, no process per conversion.
- The HTTP code is ours to keep correct: it has unit tests (limits, methods, malformed heads,
  truncation at every length) and an integration test against the real binary.
- A pathological document can keep one conversion thread busy until it finishes; the server
  stays responsive because requests stop waiting after the budget and the number of running
  conversions is capped.
