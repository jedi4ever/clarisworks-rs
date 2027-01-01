# Embedding the viewer: link to a file, iframe, `<clarisworks-viewer>`, postMessage

The static viewer ([web-viewer.md](web-viewer.md)) is published at
**<https://jedi4ever.github.io/clarisworks-rs/>** (GitHub Pages, ADR 0050). Besides dropping
files on it, it can open a file that is on the web, and other pages can embed it. The file is
still read and converted only in the reader's browser: the viewer has no server.

## Link to a file: URL parameters

```text
https://jedi4ever.github.io/clarisworks-rs/?src=<https URL of the file>&view=pdf&page=2
```

| Parameter | Values | What |
|---|---|---|
| `src` | an `https://` URL, at most 2048 characters, URL-encoded | fetched once and opened, as if dropped. Refused: `http:`, `javascript:`, `data:`, `blob:`, `file:` and every other scheme, a user name or password in the URL, spaces and control characters |
| `view` | `document`, `info`, `text`, `tables`, `pictures`, `pdf`, `json`, `markdown` (the tab names) | the tab shown first; a tab the document leaves empty falls back to `document` |
| `page` | a whole number from 1 | the page the document view (scrolled to it) and the `pdf` view (`#page=N` for the browser's PDF viewer) open at, and the page the grid focuses; past the end the last page shows, with a notice. The viewer keeps it up to date as the reader pages (`history.replaceState`, ADR 0060), so a copied address opens the same page |
| `embed` | `1` | the minimal chrome: no sidebar and no landing text; the tabs, the *download ▾* menu (PDF, Word, Excel, HTML, Markdown, text, JSON, as in the full viewer), *open in full viewer ↗* (the same file in the full page) and *download* (the original file) |

A bad value is ignored and the page says which one. The fetch is made with
`credentials: "omit"` (no cookies, no HTTP authentication), `referrerPolicy: "no-referrer"`,
in CORS mode, and is capped like a dropped file: a `Content-Length` over 512 MiB
(`Limits::default()`) is refused before reading, and the download stops as soon as more
than 512 MiB arrived. Parsing then uses the same limits as every other entry point.

When a file was opened from `?src=`, a **share / embed** button shows the link, an iframe
snippet and the custom element for it, ready to copy.

### CORS: which hosts work

A page may read a file from another site only when that site allows it with the
`Access-Control-Allow-Origin` response header (`*`, or `https://jedi4ever.github.io`).
Without it the browser blocks the read and the viewer says so (*… does not allow other
sites to read the file. The host must send Access-Control-Allow-Origin …*).

- **GitHub**: use the raw file, which `raw.githubusercontent.com` serves with
  `Access-Control-Allow-Origin: *`:

  ```text
  https://jedi4ever.github.io/clarisworks-rs/?src=https%3A%2F%2Fraw.githubusercontent.com%2FOWNER%2FREPO%2Fmain%2Fdocs%2Fletter.cwk
  ```

  The `github.com/OWNER/REPO/blob/...` page is HTML, not the file, and sends no CORS header.
- **GitHub Pages** sites send `Access-Control-Allow-Origin: *` too.
- **Your own server**: add the header for the files, e.g. nginx
  `add_header Access-Control-Allow-Origin *;` in the location that serves them.
- Hosts that need a login or a cookie do not work: the viewer never sends credentials. Use
  postMessage (below) from a page that already has the bytes.

## Iframe

```html
<iframe src="https://jedi4ever.github.io/clarisworks-rs/?embed=1&amp;src=https%3A%2F%2Fraw.githubusercontent.com%2FOWNER%2FREPO%2Fmain%2Fletter.cwk&amp;view=document"
  width="100%" height="600" style="border:1px solid #ccc"
  sandbox="allow-scripts allow-same-origin allow-downloads allow-popups allow-popups-to-escape-sandbox"
  referrerpolicy="no-referrer" loading="lazy" title="ClarisWorks document"></iframe>
```

The sandbox tokens, each needed:

| Token | Why |
|---|---|
| `allow-scripts` | the viewer is JavaScript, a WebAssembly module and a module worker |
| `allow-same-origin` | the viewer keeps its own origin (`jedi4ever.github.io`), so it may load its worker and wasm module and fetch `sample.cwk`. It gives the frame no access to the host page, which is another origin. (Never combine these two tokens for a frame of your *own* origin: that frame could remove its sandbox.) |
| `allow-downloads` | the download menu and links (PDF, Word, Excel, HTML, Markdown, text, JSON, CSV, pictures, the original file) |
| `allow-popups`, `allow-popups-to-escape-sandbox` | *open in full viewer ↗* and *open in a new tab* (PDF) open a normal, unsandboxed tab |

Not given: `allow-forms`, `allow-modals`, `allow-top-navigation*`: the viewer needs none.

## The custom element

```html
<script type="module" src="https://jedi4ever.github.io/clarisworks-rs/embed.js"></script>
<clarisworks-viewer src="https://raw.githubusercontent.com/OWNER/REPO/main/letter.cwk"
  view="document" height="600"></clarisworks-viewer>
```

`embed.js` (about 160 lines, no dependencies, `web/src/embed.js`) defines
`<clarisworks-viewer>`, which draws the iframe above in its shadow root:

| Attribute | Default | What |
|---|---|---|
| `src` | none | the file; relative URLs resolve against the host page; must end up `https:` |
| `view`, `page` | `document`, none | as the URL parameters; changing `page` later sends `clarisworks:goto` to the frame (no reload) |
| `height` | `600` | pixels, 100 to 10000 |
| `title` | `ClarisWorks document` | the frame's accessible name |
| `viewer` | the folder `embed.js` was loaded from | another copy of the viewer (`https:` only; a module script from another origin needs `Access-Control-Allow-Origin` on `embed.js`, which GitHub Pages sends) |

Without `src` the element shows the embed-mode drop zone (a reader may drop a file into it)
and waits for `open()`:

```js
const viewer = document.querySelector("clarisworks-viewer");
viewer.addEventListener("clarisworks-opened", (event) => console.log(event.detail)); // {type, kind, pages}
const bytes = await (await fetch("/private/letter.cwk", { credentials: "include" })).arrayBuffer();
await viewer.open("letter.cwk", bytes); // waits for clarisworks:ready, then transfers the bytes
```

`viewer.goto(3)` (or `viewer.setAttribute("page", "3")`) shows page 3 of the open file.

The element re-dispatches the frame's messages as `clarisworks-ready`, `clarisworks-opened`
and `clarisworks-failed` DOM events, checking that they come from its own frame and the
viewer's origin.

## postMessage protocol

For hosts that have the bytes but cannot (or should not) expose the file to CORS: a page
behind a login, a file the host's user picked, generated bytes.

| Direction | Message | When |
|---|---|---|
| viewer → parent | `{type: "clarisworks:ready", protocol: 1}` | once, when the viewer listens (target origin `*`; it says nothing about a document) |
| parent → viewer | `{type: "clarisworks:open", name, bytes}` | any time after `ready`; `bytes` an `ArrayBuffer`, best transferred: `frame.contentWindow.postMessage(msg, "https://jedi4ever.github.io", [msg.bytes])` |
| viewer → parent | `{type: "clarisworks:opened", kind, pages}` | after a file the parent sent (or the iframe's `src=`) opened: the header's kind (`WordProcessing`, `Drawing`, …) and the page count of the document view |
| viewer → parent | `{type: "clarisworks:failed"}` | that file did not open (no reason: it could quote the file) |
| parent → viewer | `{type: "clarisworks:goto", page}` | any time after `ready`: show page `page` (a whole number, 1 to 100000; past the end the last page, with a notice) in the document or PDF view; before a file opened, it becomes the page the file opens at. ADR 0060 |

The viewer checks every incoming message exactly: it must come from `window.parent`; the
object must have exactly the keys `type`, `name`, `bytes` (`type`, `page` for `goto`); `name` 1 to 255 characters with
no control characters or slashes; `bytes` a non-empty `ArrayBuffer` of at most 512 MiB.
Anything else, including unknown `type`s, is ignored silently. Nothing in a message is
evaluated or put into the page as HTML; the file goes through the same parser and sandboxed
views as a dropped file.

**Origins.** The viewer accepts a file from a parent of any origin: data only flows in, and
a page that embeds the viewer could as well show the reader its own copy. What goes out is
limited to the three outgoing messages above: never the document's text, name, pictures or
bytes. The page grid and the info pane (ADR 0060) show the embedded reader only what the tabs
already show; nothing of them goes to the host.
`opened`/`failed` go to the sender's origin for a posted file; for an iframe's `src=` file
(whose URL the parent wrote) to `*`. A file the reader drops into an embedded viewer
produces no message at all. Hosts should check `event.origin` is the viewer's origin before
trusting `ready`/`opened` (the custom element does).

## Security summary

ADR 0050 has the full review. In short: the remote fetch happens only for the URL the
reader opened (or a page they visit embeds), without credentials or referrer; the content
is rendered by the same sandboxed paths as a dropped file (document HTML in
`<iframe sandbox="">` from a `blob:` URL, everything else as text); the page's
Content-Security-Policy is a `<meta>` tag (GitHub Pages cannot send headers), whose only
change for this is `connect-src 'self' https:`. `frame-ancestors` cannot be set from a meta
tag, so the site can be framed by any page — by design, that is what embedding is.
