# Desktop app: `desktop/`

The static web viewer ([web-viewer.md](web-viewer.md)) as an app for macOS, Linux and
Windows: double-click a ClarisWorks or AppleWorks file and it opens; save the PDF, HTML,
Markdown, CSV or pictures through the normal save panel. Parsing still happens in the app's
web view with the WebAssembly module, offline, exactly as in the browser. Decisions,
alternatives and threat model: [ADR 0043](adrs/0043-desktop-app-tauri-around-the-static-viewer.md).

## Install

Each `v*` release has the installers (built by `.github/workflows/release.yml`):

| OS | File | Notes |
|---|---|---|
| macOS 11+ (Apple Silicon and Intel) | `cwk-desktop-<tag>-macos-universal.dmg` (or `.app.tar.gz`) | drag *ClarisWorks Viewer* to Applications; first start: see Gatekeeper below |
| Linux x86_64 (Debian, Ubuntu) | `cwk-desktop-<tag>-linux-amd64.deb` | `sudo apt install ./cwk-desktop-*.deb`; needs `libwebkit2gtk-4.1-0` (apt pulls it in) |
| Linux x86_64 (other) | `cwk-desktop-<tag>-linux-x86_64.AppImage` | `chmod +x` and run; no file associations |
| Windows 10/11 x64 | `cwk-desktop-<tag>-windows-x64-setup.exe` (per user) or `.msi` | uses the WebView2 runtime that ships with Windows 11 (the installer fetches it on 10 if missing); SmartScreen warns about the unsigned installer: *More info > Run anyway* |

`SHA256SUMS` in the release lists every file: `shasum -a 256 -c SHA256SUMS --ignore-missing`.

### macOS: Gatekeeper

Release builds are ad-hoc signed, not signed with an Apple Developer ID or notarized (until
the maintainer adds the signing secrets, below). macOS then refuses the first start with
"cannot be opened because the developer cannot be verified". Once per install:

- **Right-click** (or Ctrl-click) *ClarisWorks Viewer* in Applications > **Open** > **Open**; or
- macOS 15 and later: try to open it, then **System Settings > Privacy & Security** >
  *ClarisWorks Viewer was blocked* > **Open Anyway**; or
- in a terminal: `xattr -dr com.apple.quarantine "/Applications/ClarisWorks Viewer.app"`.

## Using it

Everything in [web-viewer.md](web-viewer.md#using-it) works the same (tabs `1`–`8`, `j`/`k`,
filter, encodings, *open files…* / *open folder…*). In addition:

- **Double-click** a `.cwk`, `.cws` or `.cwd` file, or use *Open With > ClarisWorks Viewer*.
  On macOS, files without an extension open too when they carry a ClarisWorks type code
  (`CWWP` word processing, `CWDB` database, `CWSS` spreadsheet, `CWGR` drawing, `CWPT`
  painting) or creator `BOBO`. The app registers as an *alternate* handler: it does not take
  over files another app already owns; choose it once in *Get Info > Open with > Change All*
  (macOS) or *Open with > Choose another app > Always* (Windows).
- **File > Open…** (`Ctrl+O` / `Cmd+O`): the native open panel; several files at once.
- **Drag and drop** files or folders onto the window, as in the browser.
- **Command line**: `cwk-desktop FILE...` (Linux, Windows; on macOS
  `open -a "ClarisWorks Viewer" FILE`).
- **Saving**: every entry of the *download ▾* menu (PDF, Word, Excel, HTML, Markdown, text,
  JSON; `d` opens it), every *download* button and **File > Save As…** (`Ctrl+Shift+S` /
  `Cmd+Shift+S`, what the tab shows) open the native save panel with cwk's file name. The
  pictures tab asks once per picture.
- Links in the markdown tab and the PDF's *open in a new tab* do nothing in the app (it shows
  only its own pages, ADR 0043).

On Linux the .deb installs a MIME type `application/x-clarisworks` (`*.cwk`, `*.cws`,
`*.cwd`, and files with `BOBO` at byte 4) so file managers offer the app.

## Building from source

The app is the crate `cwk-desktop` in `desktop/` (its own cargo workspace and `Cargo.lock`,
not part of the root workspace or `make check`):

| Path | What |
|---|---|
| `desktop/src/lib.rs` | builder: plugins, menu, commands, window, macOS open events |
| `desktop/src/documents.rs` | files the user opened: granted by id, read once |
| `desktop/src/save.rs` | Save As: suggested-name cleaning, panel filters, writing the chosen path |
| `desktop/src/commands.rs` | the four commands the page may call |
| `desktop/src/menu.rs`, `window.rs` | menu bar; the window and its navigation allow-list |
| `desktop/src/file_type.rs` | registered extensions and type codes, command-line paths |
| `desktop/src/smoke.rs` | `CWK_DESKTOP_SMOKE=1`: quit once the page loaded (and opened the file) |
| `desktop/tauri.conf.json`, `capabilities/`, `Info.plist`, `linux/` | bundle, CSP, permissions, file types |
| `web/src/lib/native.js`, `engine.js` | the page's side: Tauri adapter; the one door to the parser |

```sh
make web                 # web/dist (docs/web-viewer.md)
make desktop-check       # copies web/dist to desktop/dist; rustfmt, clippy, unit tests
make desktop             # installers for this OS into desktop/target/release/bundle/
```

`make desktop` runs the Tauri CLI 2.13.1 through `npx` (Node 18+); `TAURI="cargo tauri" make
desktop` uses an installed `cargo install tauri-cli --version 2.13.1 --locked`.

Per OS:

- **Linux**: `sudo apt install libwebkit2gtk-4.1-dev libayatana-appindicator3-dev
  librsvg2-dev libxdo-dev patchelf` (Debian 12, Ubuntu 22.04 or later).
- **macOS**: Xcode Command Line Tools; for a universal app `rustup target add
  aarch64-apple-darwin x86_64-apple-darwin`, then `cd desktop && npx @tauri-apps/cli@2.13.1
  build --target universal-apple-darwin`.
- **Windows**: Visual Studio Build Tools (C++), WebView2 (built into Windows 11); run the
  scripts from Git Bash with `PYTHON=python`.

### Without webkit2gtk: Docker

`scripts/desktop-docker.sh` (or `make desktop-docker`) does it all in a `rust:1-bookworm`
image with the libraries and Xvfb: `check` (rustfmt, clippy, tests), `bundle` (.deb and
AppImage), `smoke` (starts the release binary headless with
`crates/clarisworks/tests/fixtures/hello.cwk`; passes when the page reports that the wasm
module loaded and the file opened). Everything runs in one throw-away container (cargo's
registry and target dir inside it, thin LTO to save time), so the host keeps only
`desktop/dist`; `CWK_DESKTOP_OUT=DIR` copies the bundles out. `scripts/desktop-docker.sh
clean` removes the image (about 3.4 GB).

### Signing (hooks, not active)

The `desktop` job in `release.yml` signs and notarizes the macOS app when these repository
secrets exist; without them it signs ad hoc:

| Secret | What |
|---|---|
| `APPLE_CERTIFICATE` | the Developer ID Application certificate as a base64 `.p12` |
| `APPLE_CERTIFICATE_PASSWORD` | its password |
| `APPLE_SIGNING_IDENTITY` | e.g. `Developer ID Application: Name (TEAMID)` |
| `APPLE_ID`, `APPLE_PASSWORD`, `APPLE_TEAM_ID` | notarization (an app-specific password) |

Windows signing needs a code-signing certificate and `bundle.windows.certificateThumbprint`
(or a `signCommand`) in `tauri.conf.json`; not set up.

## Tests

- `make desktop-check` / CI: 17 Rust unit tests: granted files read once, unknown ids
  refused, save-name cleaning, panel filters, header decoding, navigation allow-list, smoke
  exit codes, the bundle's extensions/type codes/MIME file agree, the CSP equals the web
  viewer's plus the IPC endpoints, no remote URL or plugin permission in the capabilities,
  the version equals the workspace's.
- `make test-web` (in `make check`): `web/test/native.test.js` (adapter on and off) and
  `engine.test.js` (the engine contract).
- Smoke start: CI (Linux gating, macOS and Windows best effort) and
  `scripts/desktop-docker.sh smoke`.
- By hand: double-click association, Open panel, Save As panel and drag and drop need a
  desktop session; checked on Linux in the Docker image under Xvfb only so far: the release
  binary started, the page loaded (`page Finished: /`), the wasm module compiled and
  `hello.cwk` from the command line opened through `read_opened` (`smoke run done, exit 0`);
  the .deb (4.9 MiB) holds `usr/bin/cwk-desktop`, the `.desktop` file and the MIME file.
