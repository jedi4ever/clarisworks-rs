# 0043. Desktop app: Tauri around the static viewer

Status: accepted (2026-12-30)

## Context

People who keep old ClarisWorks and AppleWorks files want to double-click one and see it,
without a terminal (`cwk`), a server (`cwk serve`, ADR 0019) or a hosted web page. The static
web viewer (`web/dist`, ADR 0032) already does everything a viewer needs, fully client-side:
parse in a worker with the wasm module, eight tabs, saves of PDF, HTML, Markdown, CSV and
pictures. What a browser cannot do is be the default app for `.cwk` files, receive a file
from the OS, or save through the native save panel.

The maintainer asked for the cheapest desktop app that keeps the web viewer unchanged.

## Options

| Option | Size | Native open / save / file types | New code | Notes |
|---|---|---|---|---|
| **Tauri v2** around `web/dist` | 9.5 MB binary with the page embedded; .deb 4.9 MiB (AppImage 96 MiB: it bundles WebKitGTK) | yes (Rust side) | ~500 lines Rust, ~100 JS | the page stays as is; webview differs per OS |
| PWA (install from a hosted page) | 0 | partly: File Handling API in Chromium only, no `.cwk` association on macOS/Safari, Firefox | none | needs hosting; GitHub Pages is off (private repo) |
| Electron | ~100 MB+ (Chromium + Node) | yes | similar to Tauri, in JS | one engine everywhere, but Node in the app widens the attack surface and the size is ten times larger |
| Native GUI (egui, iced, Slint, AppKit/GTK) | ~10–20 MB | yes | the whole viewer again: tabs, tables, PDF view, HTML view need a web view anyway | duplicates the viewer; a second UI to maintain |

## Decision

1. **Tauri v2 (2.13.1, pinned exactly)** in `desktop/`: a crate `cwk-desktop` with its own
   cargo workspace and `Cargo.lock`, excluded from the root workspace, so `make check` builds
   without webkit2gtk. `make desktop-check` (rustfmt, clippy pedantic `-D warnings`, unit
   tests) and `make desktop` (installers) are separate; `scripts/desktop-docker.sh` runs them
   plus a headless start on machines without webkit2gtk. `make check` still formats
   `desktop/`.
2. **The page is the web viewer, unchanged.** `scripts/build-desktop-frontend.sh` copies
   `web/dist` to `desktop/dist` and drops only the meta CSP (the same policy comes as a
   header, below). Parsing stays in the webview's wasm worker: sandboxed, the same output as
   the web viewer. Two small modules do the rest:
   - `web/src/lib/engine.js`: the views reach the parser only through `open` / `tab` /
     `cancel`; v1 is the wasm worker. A native backend (commands calling clarisworks-render,
     binary IPC responses) would implement the same three calls.
   - `web/src/lib/native.js`: when `window.__TAURI__` exists, files the OS opens come in
     through commands and every download link, the `d` key and the menu's Save As go through
     the native save panel; in a browser it does nothing (`node --test` covers both).
3. **Native touches**: file associations (`.cwk`, `.cws`, `.cwd`; on macOS also the type codes
   `CWWP` `CWDB` `CWSS` `CWGR` `CWPT` and the creator `BOBO` through `desktop/Info.plist`; on
   Linux a shared-mime-info file with the `BOBO` magic in the .deb); command-line paths
   (Linux, Windows) and `RunEvent::Opened` (macOS); File > Open... and Save As... in the menu;
   drag and drop is the page's own (folders too; Tauri's native drop handler is off).
4. **Security.** Documents are untrusted; the page is trusted code we ship. The goal is that
   a document that compromised the page (a parser bug in wasm, a renderer escape) still can
   read no file and write none except where the user clicks Save.
   - No remote content: assets are embedded (`frontendDist`, no `devUrl`); the window refuses
     navigation to anything but the app origin, its `blob:` URLs and `about:blank`.
   - CSP: the web viewer's policy, plus `ipc: http://ipc.localhost` in `connect-src` (a unit
     test compares it with `web/src/index.html`); Tauri may not rewrite `style-src` (the
     document frame needs its inline styles); `freezePrototype` on.
   - Capabilities: `core:event:allow-listen/unlisten` and our four commands, nothing else
     (no fs, shell, http, opener, dialog plugin permissions). Commands are declared in
     `build.rs` (`AppManifest`), so each needs an explicit permission.
   - Reading: the page never names a path. A file opened by the user (association, argv,
     Open panel, macOS open event) is granted with an id; `read_opened(id)` reads it once,
     regular files up to 512 MiB only.
   - Writing: `save_as` takes bytes and a suggested name, cleaned (no folders, no reserved
     characters); the user picks the path in the native panel; only that path is written.
   - The dialog plugin is used from Rust only.
   Residual risks: a compromised page can show the save panel repeatedly or offer misleading
   bytes under a plausible name (the user still chooses where); it can read the files the user
   opened (it shows them anyway); the system webview's own bugs are patched by the OS vendor,
   not by us (WebKitGTK on Linux through distribution updates).
5. **Releases**: `release.yml` builds `web/dist` once and the desktop installers on
   `macos-latest` (universal `.dmg` + `.app`), `ubuntu-22.04` (`.deb`, AppImage) and
   `windows-latest` (`.msi`, NSIS `.exe`) with the Tauri CLI 2.13.1 from npm, runs the unit
   tests and a smoke start (`CWK_DESKTOP_SMOKE=1` opens `hello.cwk`; gating on Linux), and
   the existing `publish` job (the only one with `contents: write`) attaches them to the
   release. macOS builds are ad-hoc signed unless the `APPLE_*` Developer ID secrets exist,
   then the Tauri CLI signs and notarizes; Windows builds are unsigned.
6. **Licences**: `desktop/deny.toml` is the root policy plus named MPL-2.0 exceptions
   (`option-ext`, linked; the cssparser family, build time only).
   `third_party.py --desktop` writes `THIRD-PARTY-LICENSES-desktop.md` into the bundle.

## Measurements: is a native backend worth it?

Open + render PDF, the five largest distinct public corpus files (0.4–1.2 MB), median of 5,
on the development box (AMD EPYC, Linux). WebAssembly: the wasm-web build after `wasm-opt`
in Node 18 (`tools/wasm/bench.cjs`), parse and PDF in-process, module compiled once (58 ms).
Native: `cwk pdf` as a whole process (start, read, parse, render, write).

| File | Bytes | wasm parse | wasm PDF | wasm total | native `cwk pdf` |
|---|---|---|---|---|---|
| teacurran `blank_painting_6.2.9_osx.cwk` | 1,236,901 | 17.6 ms | 11.0 ms | 28.6 ms | 18.8 ms |
| teacurran `drawing_6.2.9_osx.cwk` | 452,463 | 7.7 ms | 8.3 ms | 16.0 ms | 12.2 ms |
| infinite-mac Personal Hip Web Page | 418,629 | 6.5 ms | 16.5 ms | 23.0 ms | 16.4 ms |
| infinite-mac Hip Slide | 411,719 | 6.0 ms | 57.9 ms | 63.9 ms | 49.8 ms |
| infinite-mac Personal Classic Web Page | 411,464 | 6.0 ms | 12.5 ms | 18.5 ms | 17.0 ms |
| Hip Slide padded with zeros to 100 MB | 104,857,600 | 1,712 ms | 74 ms | 1,786 ms | 930 ms |

WebAssembly costs 1.1–1.5 times native on real files, all under 65 ms, and about 1.9 times on
a 100 MB file (where the desktop app also copies the bytes once through the IPC). That does
not justify a second code path now: v1 stays on wasm, and `engine.js` keeps the door open for
a native backend if photo-heavy documents of 100 MB turn out to be common.

## Consequences

- One viewer for browser and desktop; a fix to the page ships in both.
- The webview differs per OS (WKWebView, WebView2, WebKitGTK): the PDF tab's inline viewer
  depends on it (WebKitGTK shows none; the save button works everywhere).
- Unsigned builds meet Gatekeeper (right-click > Open, or System Settings > Privacy &
  Security > Open Anyway) and SmartScreen; signing needs an Apple Developer ID and a
  Windows certificate, both left as hooks.
- No single-instance handling yet: a second double-click on Linux/Windows starts a second
  window. No recent-files menu yet.
- The first real CI run happens after merge, on a tag or a manual dispatch.
