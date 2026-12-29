# Web viewer: `cwk serve`

`cwk serve` serves a folder of ClarisWorks documents to a browser and shows, per document,
what `cwk` makes of it: the document itself, `info`, text, tables, pictures, the PDF and the
JSON model. Everything is converted inside the `cwk` process (no external programs, no
Python). It is a reading and debugging aid: every tab shows what went wrong (parse errors,
PDF warnings, a caught panic) above its content. Decisions: ADR 0019.

## Running it

```sh
cargo build --release -p cwk-cli
target/release/cwk serve --root ~/documents --host 127.0.0.1 --port 8640
```

| Option | Default | Meaning |
|---|---|---|
| `--root DIR` | `.` | folder served; nothing outside it is reachable |
| `--host ADDR` | `127.0.0.1` | address to bind; `0.0.0.0` / `::` need `--allow-any-host` |
| `--port N` | `8640` | port (`0` picks a free one; the address is printed on stderr) |
| `--allow-any-host` | off | allow binding every interface |
| `--encoding NAME` | `auto` | default text encoding: `auto`, `mac-roman`, `windows-1252`, `shift-jis` |
| `--workers N` | `4` | requests handled at once (1 to 64) |
| `--cache-mb N` | `256` | memory for converted outputs (least recently used go first) |

Bind it to a private address (loopback or a VPN interface), not to every interface: there is
no login. The log (stderr) has one line per request with method, route, status and time;
queries, and so file names, are never logged.

## Pages

| URL | What |
|---|---|
| `/` | search box (`?q=`, every word must occur in the path) and folder tree with file counts and each document's generation and kind |
| `/file?p=PATH&tab=document` | the document in a sandboxed `<iframe>` of `/html?p=PATH` (the default tab) |
| `/file?p=PATH&tab=info` | `cwk info` |
| `/file?p=PATH&tab=text&enc=auto` | `cwk text` with an encoding selector |
| `/file?p=PATH&tab=tables` | every spreadsheet and database as an HTML table (first 1000 rows) plus CSV downloads |
| `/file?p=PATH&tab=pictures` | pictures, previews and bitmaps as PNG in a grid; EPS and undecodable PICT as downloads |
| `/file?p=PATH&tab=pdf` | `cwk pdf` in an `<object>`, with open and download links (`/pdf?p=PATH[&download=1]`) |
| `/file?p=PATH&tab=json` | `cwk json` (raw: `/json?p=PATH`) |
| `/asset?p=PATH&step=STEP&name=NAME` | one picture (`STEP` = `pictures`) or CSV (`tables`) the conversion produced |

File pages have previous/next links in the order of the index, within the current search.
Documents are files ending in `.cwk`, `.cws` or `.cwd` (any case) and any other file whose
bytes 4 to 7 are `BOBO` (most Mac files have no extension); hidden files and folders and
symlinked folders are skipped. On the public corpus all 349 files are listed (274 of them
without a document extension).

The document tab shows the rendered document (`clarisworks_pdf::render_html`, the same pages
as `cwk html` and `cwk pdf`) in a sandboxed frame with a strict Content-Security-Policy.

## Conversions and cache

A conversion runs when a tab needs it, parses the document with `Limits::default()` (untrusted
input) and keeps the result in memory, keyed by (path, modification time, size, tab and
encoding); a changed file is converted again. A request waits up to 30 s; after that the page
says the document is still converting, and the result is cached when it is done. At most twice
`--workers` conversions run at once. A panic inside a conversion is caught and shown in the
tab; the server keeps running.

## Security

- GET and HEAD only; other methods get 405. The request head is limited to 8 KiB (431) and
  10 s; bodies are never read; one request per connection.
- `p=` must be a relative path to a document under the root: `..`, `.`, empty and hidden
  segments, absolute paths, backslashes and control characters are refused (also when
  percent-encoded), and the real path (symlinks resolved) must stay inside the root; anything
  else is 404. Assets are served only if the conversion of that document produced them.
- Every name and text is HTML-escaped; pages contain no scripts. Responses carry
  `Content-Security-Policy` (`default-src 'none'; img-src 'self' data:; style-src
  'unsafe-inline'; frame-src 'self'; object-src 'self'; ...` on HTML pages, `default-src
  'none'` on the rest; `/html` adds `sandbox`), `X-Content-Type-Options: nosniff`,
  `Referrer-Policy: no-referrer`, `X-Frame-Options: SAMEORIGIN` and `Cache-Control: no-store`.

## As a user service (systemd)

```ini
# ~/.config/systemd/user/cwk-serve.service
[Unit]
Description=cwk serve
After=network-online.target
Wants=network-online.target

[Service]
ExecStart=%h/clarisworks-rs/target/release/cwk serve --root %h/documents --host 127.0.0.1 --port 8640
Restart=on-failure

[Install]
WantedBy=default.target
```

```sh
systemctl --user daemon-reload && systemctl --user enable --now cwk-serve
loginctl enable-linger "$USER"        # keep it running after logout
systemctl --user restart cwk-serve    # after pulling and rebuilding
journalctl --user -u cwk-serve        # logs
```

When binding a VPN address, keep the `network-online` lines (or use `Restart=always` with
`RestartSec=5`) so the address exists when the service starts.

## Tests

`cargo test -p cwk-cli`: unit tests next to each module in `crates/cwk-cli/src/serve/` (path
confinement, escaping, routes on a temporary root of synthetic documents, headers, methods,
bind refusal, panic isolation, cache eviction) and `tests/serve_cli_test.rs`, which starts the
real binary on `127.0.0.1:0` and fetches pages.

## The Python viewer (until it is retired)

`tools/viewer/cwk_viewer.py` is the earlier viewer: standard-library Python that runs the `cwk`
binary per document and tab and caches the outputs on disk (`--cache DIR`). It stays until
`cwk serve` is deployed where it runs, then it is removed (ADR 0019).

```sh
python3 tools/viewer/cwk_viewer.py --root ~/documents --cwk target/release/cwk \
    --host 127.0.0.1 --port 8640
```

Options: `--root`, `--cwk`, `--host`, `--port`, `--cache`, `--timeout` (seconds per `cwk`
run), `--workers`, `--allow-any-host` (also `CWK_VIEWER_*` environment variables). It only
lists `.cwk`, `.cws` and `.cwd` files and answers other methods with 501. Tests:
`cd tools/viewer && python3 -m unittest` (part of `make test-python`).
