# 0050. GitHub Pages viewer and embedding

Status: accepted (2026-12-30). Amends [ADR 0032](0032-static-client-side-web-viewer.md)
(hosting, `connect-src`).

## Context

The repository is now public (MIT, ADR 0048). ADR 0032 built `web/dist`, a static viewer that
parses dropped files in the browser, but kept it off the web: publishing was the
maintainer's decision. The maintainer now wants a public page where anyone can drop a file
("the GitHub page that allows for dropping in a file") and a way to embed the viewer in
other pages pointing at a file ("embed the player pointing to a file").

Constraints: GitHub Pages serves static files under a base path (`/clarisworks-rs/`) and
cannot send response headers (no header CSP, no `frame-ancestors`); the viewer must keep its
promise that a dropped file never leaves the browser; it has no npm dependencies; and it must
not ship a document whose licence we don't control (the corpus) or a private one.

## Decision

1. **Publish `web/dist` on GitHub Pages** with `.github/workflows/web.yml`: a build job
   (page tests, `make web`, `actions/upload-pages-artifact`) and a deploy job
   (`actions/configure-pages`, `actions/deploy-pages`, environment `github-pages`, the only
   job with `pages: write` and `id-token: write`). It runs on a push to `main` touching
   `web/`, `crates/`, `Cargo.*`, `scripts/build-web.sh` or the workflow, and by hand; never on
   branch pushes or pull requests, and no longer on tags (maintainer's rule). The maintainer
   enables Pages (Source: GitHub Actions); this branch does not.
2. **Relative paths only.** Every asset is addressed relative to the page or to
   `import.meta.url`, so the same `web/dist` works at `/`, under `/clarisworks-rs/`, from
   `cwk`-less static hosts and inside the desktop app (ADR 0043).
3. **A landing drop zone.** With no file open the page says what ClarisWorks/AppleWorks files
   are, offers *choose a file…* and *try a sample*, states the privacy promise in one line
   (no upload, no analytics, no cookies) and links the repository, GitHub Releases (desktop
   app, CLI) and `docs/embedding.md`. Light and dark (`prefers-color-scheme`), keyboard
   reachable buttons with visible focus.
4. **The sample is synthetic.** `crates/clarisworks/tests/fixtures/sample.cwk` is made by the
   repository's own test builder (`fixture_test.rs`, blessed like `hello.cwk`) and copied into
   `web/dist` by `build-web.sh`. Never a corpus file (third-party licences) or a private one.
5. **URL parameters**: `src` (an `https:` URL fetched and opened), `view` (a tab name), `page`
   (the PDF view's page), `embed=1` (minimal chrome). Parsed and validated in
   `web/src/lib/params.js`; invalid values are dropped with a visible note.
6. **postMessage for hosts without CORS**: `clarisworks:ready` out, `clarisworks:open {name,
   bytes}` in, `clarisworks:opened {kind, pages}` / `clarisworks:failed` out
   (`web/src/lib/messages.js`, `embedding.js`).
7. **A drop-in custom element**, `web/src/embed.js` (`<clarisworks-viewer src view page
   height>`), self-contained so it can be copied, drawing a sandboxed iframe of the embed
   mode; plus a *share / embed* panel in the viewer for files opened from `?src=`.

## Security review

- **Remote fetch is the reader's choice.** The only fetch of a document is the `src` the
  reader's URL (or the page they visit that embeds the viewer) names. `https:` only: `http:`
  (mixed content, tampering), `javascript:`, `data:`, `blob:`, `file:` and URLs with
  credentials are refused before any request. The request carries no cookies or HTTP
  authentication (`credentials: "omit"`), no referrer (`referrerPolicy: "no-referrer"`, and
  the page's `<meta name="referrer" content="no-referrer">`), and uses CORS mode, so it can
  only read what the host deliberately makes public. It cannot reach the reader's intranet
  with their credentials; it could reach an intranet host that sends
  `Access-Control-Allow-Origin: *` for anonymous requests, which by that header already
  allows any site to read it.
- **Same caps as local files.** A `Content-Length` over 512 MiB is refused, the body read
  stops past 512 MiB, and the parser uses `Limits::default()` as for dropped files.
- **Same rendering paths.** A fetched or posted file goes through the worker and the same
  views as a dropped one: document HTML in `<iframe sandbox="">` from a `blob:` URL (no
  script, opaque origin), markdown through the two-stage sanitiser, everything else as text.
- **Messages.** Incoming: only from `window.parent`, exact shape (keys, types, name
  characters, `ArrayBuffer` size), unknown types ignored, never evaluated. Outgoing: no
  document content, only `ready` and `{kind, pages}`/`failed` for a file the parent sent or
  named; a file the reader drops into an embedded viewer produces no message. Accepting
  files from any parent origin is safe because data only flows in.
- **CSP.** Pages cannot send headers, so the policy stays a `<meta>` tag. The one change:
  `connect-src 'self' https:` (was `'self'`), needed for `src`. `script-src 'self'
  'wasm-unsafe-eval'`, `frame-src blob:`, `object-src blob:`, `img-src blob: data:`,
  `default-src 'none'` are unchanged. `frame-ancestors` cannot be set by a meta tag: the site
  can be framed by any page, by design (that is embedding). Clickjacking is not a concern:
  the viewer has no account, state or action with effects beyond the reader's own downloads.
- **Embed sandbox.** `allow-scripts allow-same-origin allow-downloads allow-popups
  allow-popups-to-escape-sandbox`, each justified in `docs/embedding.md`. Scripts plus
  same-origin is safe only because the viewer's origin differs from the host's; the docs say
  never to use that pair for a same-origin frame.
- **No storage, analytics or third-party requests**: unchanged; the Pages site loads only its
  own files. GitHub, as the host, sees the page request (as any host would), not the file.

## Alternatives

- **Netlify/Cloudflare Pages** (could send a real CSP header and `frame-ancestors`): another
  account and service for the maintainer; GitHub Pages is free for public repositories and
  next to the code. A host with headers can serve the same `web/dist`.
- **A proxy for CORS-less hosts**: would make the site a server that sees files and could be
  abused as an open proxy; postMessage covers hosts that have the bytes.
- **`page=N` for the document view**: needs script in the document frame or page anchors in
  the HTML writer; the frame stays script-free, so `page` applies to the PDF view only.
- **Sending text or names out to the parent** (for search or titles): would let any page that
  frames the viewer read files the reader drops into it. Only kind and page count go out.

## Consequences

- The public viewer is rebuilt and redeployed after every merge that touches it; until Pages
  is enabled the deploy job fails while the build job passes.
- Anyone can link to `?src=` of a public file or embed it; hosts must send CORS headers or use
  postMessage. `raw.githubusercontent.com` works out of the box.
- `web.yml` no longer builds on tags; a release still builds `web/dist` in `release.yml`.
