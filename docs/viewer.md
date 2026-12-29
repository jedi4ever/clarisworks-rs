# Web viewer

`tools/viewer/cwk_viewer.py` serves a folder of ClarisWorks documents to a browser and shows,
per document, what `cwk` makes of it. It is a debugging aid for the parser: every page shows
the exit code and stderr of the `cwk` run behind it. Python 3 standard library only.

## Pages

| URL | What |
|---|---|
| `/` | search box (`?q=`, every word must occur in the path) and folder tree with file counts; documents already converted show generation and kind |
| `/file?p=PATH&tab=info` | `cwk info` |
| `/file?p=PATH&tab=text&enc=auto` | `cwk text --encoding ENC` with an encoding selector |
| `/file?p=PATH&tab=tables` | every CSV from `cwk table --out` as an HTML table (first 1000 rows) plus download links |
| `/file?p=PATH&tab=pictures` | PNG pictures, previews and bitmaps from `cwk images --out` as a grid; EPS and `.pct` as downloads |
| `/file?p=PATH&tab=pdf` | `cwk pdf` in an `<iframe>`, with open and download links (`/pdf?p=PATH[&download=1]`) |
| `/json?p=PATH` | `cwk json` |

File pages have previous/next links (in the order of the index, within the current search).
Documents are files ending in `.cwk`, `.cws` or `.cwd` (case-insensitive); hidden files and
folders are skipped.

## Running it

```sh
cargo build --release -p cwk-cli
python3 tools/viewer/cwk_viewer.py --root ~/documents --cwk target/release/cwk \
    --host 127.0.0.1 --port 8640
```

| Option | Environment | Default | Meaning |
|---|---|---|---|
| `--root DIR` | `CWK_VIEWER_ROOT` | (required) | folder served; nothing outside it is reachable |
| `--cwk PATH` | `CWK_VIEWER_CWK` | `cwk` | the `cwk` binary |
| `--host ADDR` | `CWK_VIEWER_HOST` | `127.0.0.1` | address to bind; `0.0.0.0`/`::` need `--allow-any-host` |
| `--port N` | `CWK_VIEWER_PORT` | `8640` | port |
| `--cache DIR` | `CWK_VIEWER_CACHE` | `$XDG_CACHE_HOME/cwk-viewer` (`~/.cache/cwk-viewer`) | converted outputs (mode 700) |
| `--timeout S` | | `60` | seconds per `cwk` run |
| `--workers N` | | `4` | `cwk` runs at once |

Bind it to a private address (loopback or a VPN interface), not to every interface: there is no
login. Requests are logged without their query string, so file names stay out of the log.

## Cache

`cwk` runs on demand, once per (document path, document mtime and size, `cwk` binary mtime and
size, step). Rebuilding `cwk` therefore invalidates every result; old entries stay on disk until
the cache folder is deleted. Timeouts and failures to start `cwk` are not cached; non-zero exits
are (they only change when the document or `cwk` does). Results are written to a temporary
folder and renamed into place, and one lock per entry keeps concurrent requests from running
the same conversion twice.

## Security

- GET only; other methods get 501.
- `p=` must be a relative path to a document under the root: `..`, `.`, empty segments,
  absolute paths, backslashes and NUL are refused, and the real path (symlinks resolved) must
  stay inside the root; anything else is 404. Pictures and CSV files are served only if they
  are among the files `cwk` wrote for that document.
- Every name and text is HTML-escaped. HTML pages carry
  `Content-Security-Policy: default-src 'none'; style-src 'self'; img-src 'self'; frame-src 'self'; ...`
  (no scripts at all); every response has `X-Content-Type-Options: nosniff`,
  `Referrer-Policy: no-referrer` and `Cache-Control: no-store`.

## As a user service (systemd)

```ini
# ~/.config/systemd/user/cwk-viewer.service
[Unit]
Description=cwk viewer

[Service]
ExecStart=/usr/bin/python3 %h/clarisworks-rs/tools/viewer/cwk_viewer.py --root %h/documents --cwk %h/clarisworks-rs/target/release/cwk --host 127.0.0.1 --port 8640
Restart=on-failure

[Install]
WantedBy=default.target
```

```sh
systemctl --user daemon-reload && systemctl --user enable --now cwk-viewer
loginctl enable-linger "$USER"        # keep it running after logout
systemctl --user restart cwk-viewer   # after pulling or rebuilding
journalctl --user -u cwk-viewer       # logs
```

When binding a VPN address, add `After=network-online.target` and `Wants=network-online.target`
(or `Restart=always` with `RestartSec=5`) so the address exists when the service starts.

## Tests

`cd tools/viewer && python3 -m unittest` (part of `make test-python`). The tests use a fake
`cwk` (`fake_cwk.py`) and a real server on `127.0.0.1`.
