# 0022. `cwk serve`: one static script for keyboard navigation on the viewer pages

Status: accepted (2026-12-29)

## Context

ADR 0019 kept every page of `cwk serve` free of scripts. The viewer is used to step through
about 1450 private documents; with links only, every step needs the mouse, and a long folder
has to be found again in the tree after each visit. The user asked for keyboard navigation:
previous/next, tab switching, back to the index at the same file, moving through the index.
The document HTML (`/html`) is untrusted (rendered from old files) and must stay inert.

## Options

| | links and `accesskey` only | one static script of our own | inline scripts |
|---|---|---|---|
| Plain keys (`←`, `j`, `1`) | no: `accesskey` needs browser-specific modifiers | yes | yes |
| Filter as you type, index selection | no | yes | yes |
| CSP | unchanged | `script-src 'self'` on the viewer pages only | needs `'unsafe-inline'` or per-page hashes/nonces |
| Risk | none | a script whose only input is the page's attributes | the same, plus inline code next to escaped names |

## Decision

1. **One file, `crates/cwk-cli/src/serve/app.js`**, embedded with `include_str!` and served
   at `/assets/app.js` as `text/javascript; charset=utf-8` (with `nosniff`, `default-src
   'none'` like every non-HTML response). No external file, no inline script, no `eval`,
   `fetch` or `innerHTML` (a unit test checks the source). `node --check` lints it in
   `make check`.
2. **CSP per route.** Only the index and the file page get `script-src 'self'`
   (`VIEWER_POLICY`); `/html` keeps the old policy plus `sandbox` and has no scripts; every
   other response keeps `default-src 'none'`. Tests check the policy of each route.
3. **Progressive enhancement.** Everything the script does is a real link on the page: it
   follows `a[rel=prev]`, `a[rel=next]`, `a[data-nav=up]` and `nav.tabs a[data-tab=N]`, and
   filters `li.file[data-path]`. It never holds file names or document text; the page renders
   them, HTML-escaped, into attributes. Without JavaScript the pages work as before (the
   shortcut help opens with `#help` and CSS `:target`; the search runs on the server).
4. **The document frame keeps its sandbox.** A frame without `allow-scripts` cannot forward
   keys, and the response's `sandbox` CSP makes its origin opaque, so the parent cannot listen
   inside it either. After a click inside the frame the keys go to the frame: the script shows
   a hint ("click outside it") while the frame has focus. We do not relax the sandbox for this.

## Consequences

- Viewer pages are no longer script-free; the script is small, static and ours, and the
  untrusted HTML still runs no code.
- A click inside the document pauses the shortcuts until the user clicks outside it.
- Thumbnails in the index were left out: one per document would need a pictures conversion of
  every listed file (about 1450) when the index opens.
